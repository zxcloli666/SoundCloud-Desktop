use global_hotkey::hotkey::{Code, HotKey, Modifiers};
use scd_hotkeys::{
    ChordProblem, DomChord, build_accelerator, is_media_code, is_modifier_code, is_supported_code,
    parse_accelerator, validate_accelerator,
};

#[test]
fn parses_old_frontend_and_rust_accelerators() {
    let cases = [
        ("Control+Alt+ArrowRight", "Control+Alt+ArrowRight"),
        ("Super+Shift+KeyL", "Shift+Super+KeyL"),
        ("Alt+Space", "Alt+Space"),
        ("F13", "F13"),
        ("Control+Digit1", "Control+Digit1"),
        ("Shift+Super+Space", "Shift+Super+Space"),
        ("Control+Shift+Space", "Control+Shift+Space"),
        (
            "  Super+Shift+Alt+Control+KeyA  ",
            "Control+Alt+Shift+Super+KeyA",
        ),
        ("Shift+F24", "Shift+F24"),
        ("Control+NumpadEnter", "Control+NumpadEnter"),
        ("Alt+Numpad5", "Alt+Numpad5"),
        ("Control+Pause", "Control+Pause"),
        ("Control+ScrollLock", "Control+ScrollLock"),
        ("Control+PrintScreen", "Control+PrintScreen"),
    ];
    for (input, expected) in cases {
        let parsed = parse_accelerator(input).unwrap_or_else(|err| panic!("{input}: {err}"));
        assert_eq!(parsed.canonical(), expected, "{input}");
        assert_eq!(validate_accelerator(input).unwrap(), expected);
    }
}

#[test]
fn converts_to_global_hotkey_with_deterministic_id() {
    let acc = parse_accelerator("Super+Shift+KeyL").unwrap();
    let expected = HotKey::new(Some(Modifiers::SHIFT | Modifiers::META), Code::KeyL);
    assert_eq!(acc.to_hotkey(), expected);
    assert_eq!(acc.id(), expected.id());

    let f13 = parse_accelerator("F13").unwrap();
    let expected_f13 = HotKey::new(None, Code::F13);
    assert_eq!(f13.to_hotkey(), expected_f13);
    assert_eq!(f13.id(), expected_f13.id());
}

#[test]
fn rejects_missing_strong_modifier() {
    for input in [
        "KeyA",
        "Shift+KeyA",
        "Space",
        "Shift+Space",
        "F1",
        "F12",
        "Shift+F12",
        "ArrowRight",
    ] {
        assert_eq!(
            parse_accelerator(input),
            Err(ChordProblem::NeedsModifier),
            "{input}"
        );
    }
    for num in 13..=24 {
        let bare = format!("F{num}");
        let shifted = format!("Shift+F{num}");
        assert!(parse_accelerator(&bare).is_ok(), "{bare}");
        assert!(parse_accelerator(&shifted).is_ok(), "{shifted}");
    }
}

#[test]
fn rejects_media_keys() {
    for code in [
        "MediaPlayPause",
        "MediaPlay",
        "MediaPause",
        "MediaStop",
        "MediaTrackNext",
        "MediaTrackPrevious",
        "AudioVolumeUp",
        "AudioVolumeDown",
        "AudioVolumeMute",
    ] {
        assert!(is_media_code(code), "{code}");
        assert_eq!(
            parse_accelerator(code),
            Err(ChordProblem::MediaKey),
            "{code}"
        );
        let with_mod = format!("Control+{code}");
        assert_eq!(
            parse_accelerator(&with_mod),
            Err(ChordProblem::MediaKey),
            "{with_mod}"
        );
    }
}

#[test]
fn rejects_reserved_chords_regardless_of_modifier_order() {
    for input in [
        "Control+KeyK",
        "Control+Slash",
        "Super+KeyK",
        "Super+Slash",
        "Control+Equal",
        "Control+Minus",
        "Control+Digit0",
        "Control+NumpadAdd",
        "Control+NumpadSubtract",
        "Control+Numpad0",
        "Control+Shift+Equal",
        "Shift+Control+Minus",
        "Super+Digit0",
        "Shift+Super+NumpadAdd",
        "Super+Shift+Numpad0",
    ] {
        assert_eq!(
            parse_accelerator(input),
            Err(ChordProblem::Reserved),
            "{input}"
        );
    }
    assert!(parse_accelerator("Control+Alt+KeyK").is_ok());
    assert!(parse_accelerator("Alt+Equal").is_ok());
}

#[test]
fn rejects_unsupported_codes_and_bad_format() {
    for input in [
        "Control+Alt+Unknown",
        "Escape",
        "Control+Escape",
        "Control+CapsLock",
        "Control+M",
        "Control+1",
        "Control+F25",
        "Control+F0",
    ] {
        assert_eq!(
            parse_accelerator(input),
            Err(ChordProblem::Unsupported),
            "{input}"
        );
    }

    for input in [
        "",
        "   ",
        "Control",
        "Control+Shift",
        "Control+ControlLeft",
        "MetaLeft",
        "OSRight",
        "Control+",
        "+KeyA",
        "Control++KeyA",
        "Control+Control+KeyA",
        "Ctrl+KeyA",
        "Cmd+KeyA",
        "Control+KeyA+KeyB",
        "Control + KeyA",
    ] {
        assert_eq!(
            parse_accelerator(input),
            Err(ChordProblem::Invalid),
            "{input}"
        );
    }

    assert!(is_modifier_code("ControlLeft"));
    assert!(is_modifier_code("OSRight"));
    assert!(!is_modifier_code("Space"));
    assert!(is_supported_code("KeyZ"));
    assert!(is_supported_code("NumpadDecimal"));
    assert!(!is_supported_code("Escape"));
    assert!(!is_supported_code("MediaPlayPause"));
}

#[test]
fn builds_and_validates_dom_chords() {
    let chord = |code: &str, ctrl: bool, alt: bool, shift: bool, meta: bool| DomChord {
        code: code.to_owned(),
        ctrl,
        alt,
        shift,
        meta,
    };

    assert_eq!(
        build_accelerator(&chord("KeyA", true, true, false, false)),
        Ok("Control+Alt+KeyA".to_owned())
    );
    assert_eq!(
        build_accelerator(&chord("Digit0", false, true, true, false)),
        Ok("Alt+Shift+Digit0".to_owned())
    );
    assert_eq!(
        build_accelerator(&chord("ArrowRight", true, false, false, true)),
        Ok("Control+Super+ArrowRight".to_owned())
    );
    assert_eq!(
        build_accelerator(&chord("F13", false, false, false, false)),
        Ok("F13".to_owned())
    );
    assert_eq!(
        build_accelerator(&chord("KeyA", false, false, false, false)),
        Err(ChordProblem::NeedsModifier)
    );
    assert_eq!(
        build_accelerator(&chord("MediaPlayPause", true, false, false, false)),
        Err(ChordProblem::MediaKey)
    );
    assert_eq!(
        build_accelerator(&chord("KeyK", true, false, false, false)),
        Err(ChordProblem::Reserved)
    );
    assert_eq!(
        build_accelerator(&chord("ControlLeft", true, false, false, false)),
        Err(ChordProblem::Invalid)
    );
    assert_eq!(
        build_accelerator(&chord("Escape", true, false, false, false)),
        Err(ChordProblem::Unsupported)
    );
}
