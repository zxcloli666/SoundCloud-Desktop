use super::*;

const GAINS: [f64; EQ_BANDS] = [5.0, 3.0, 0.0, -2.0, -1.5, 0.0, 2.0, 4.0, -3.0, 1.0];

fn close(a: &[f64; EQ_BANDS], b: &[f64; EQ_BANDS], tolerance: f64) -> bool {
    a.iter().zip(b).all(|(a, b)| (a - b).abs() <= tolerance)
}

#[test]
fn apo_export_imports_back() {
    let text = export(&GAINS, -5.5, EqFormat::Apo);
    assert!(text.starts_with("Preamp: -5.5 dB\nFilter 1: ON LSC Fc 32 Hz Gain 5.0 dB Q 0.71\n"));
    let imported = import(&text).unwrap();
    assert!(close(&imported.gains, &GAINS, 0.15), "{:?}", imported.gains);
    assert_eq!(imported.preamp, Some(-5.5));
    assert_eq!(imported.used, EQ_BANDS);
    assert!(imported.skipped.is_empty());
    assert!(imported.deviation <= 0.2, "{}", imported.deviation);
}

#[test]
fn graphic_export_imports_back() {
    let preamp = curve::auto_preamp(&GAINS);
    let text = export(&GAINS, preamp, EqFormat::Graphic);
    assert!(text.starts_with("GraphicEQ: 20 "));
    assert_eq!(text.matches(';').count() + 1, graphic_frequencies().len());
    let imported = import(&text).unwrap();
    let restored = imported.preamp.unwrap_or(0.0);
    for frequency in curve::grid() {
        let original = response_db(&GAINS, frequency) + preamp;
        let back = response_db(&imported.gains, frequency) + restored;
        assert!(
            (original - back).abs() < 0.6,
            "{frequency}: {original} {back}"
        );
    }
}

#[test]
fn reads_peace_and_apo_variants() {
    let text = "\
# headphone correction
Device: Speakers
Preamp: -6.2 dB
Filter1: ON LSC Fc 105 Hz Gain 5.5 dB Q 0.70
Filter 2: ON PK Fc 2,2 kHz Gain -3 dB BW Oct 1.0
Filter 3: OFF PK Fc 500 Hz Gain 9 dB Q 1
Filter 4: ON HP Fc 20 Hz
Filter 5: ON HSC Fc 10000 Hz Gain -2.5 dB Q 0.7
Channel: R
Filter 6: ON PK Fc 1000 Hz Gain 6 dB Q 1
Channel: all
Filter 7: ON PK Fc 6000 Hz Gain 2 dB Q 3
";
    let imported = import(text).unwrap();
    assert_eq!(imported.used, 4);
    assert_eq!(
        imported.skipped,
        vec![
            "Filter 4: ON HP Fc 20 Hz",
            "Filter 6: ON PK Fc 1000 Hz Gain 6 dB Q 1"
        ]
    );
    assert_eq!(imported.preamp, Some(-6.2));
    assert!(imported.gains[1] > 2.0, "{:?}", imported.gains);
    assert!(imported.gains[6] < -2.0, "{:?}", imported.gains);
    assert!(imported.deviation > 0.0);
}

#[test]
fn reads_units_glued_to_numbers_and_skips_bad_values() {
    let text = "\
Preamp: -6dB
Filter 1: ON PK Fc 1kHz Gain -3dB Q 1
Filter 2: ON PK Fc 100Hz Gain 4,5dB Q 1
Filter 3: ON PK Fc 300 Hz Gain loud dB Q 1
Preamp: quiet
";
    let imported = import(text).unwrap();
    assert_eq!(imported.used, 2);
    assert_eq!(imported.preamp, Some(-6.0));
    assert_eq!(
        imported.skipped,
        vec![
            "Filter 3: ON PK Fc 300 Hz Gain loud dB Q 1",
            "Preamp: quiet"
        ]
    );
    assert!(imported.gains[1] > 2.0, "{:?}", imported.gains);
    assert!(imported.gains[5] < -1.5, "{:?}", imported.gains);
}

fn peace_file(general: &str, gains: &str, filters: &str) -> String {
    let frequencies = [
        10, 21, 42, 83, 166, 333, 577, 1000, 2000, 4000, 8000, 16000, 20000,
    ];
    let mut text = String::from("[Speakers]\r\nSpeakerId0=0\r\nSpeakerTargets0=all\r\n");
    text.push_str(&format!("[General]\r\n{general}"));
    for suffix in ["", "1"] {
        text.push_str(&format!("[Frequencies{suffix}]\r\n"));
        for (index, frequency) in frequencies.iter().enumerate() {
            text.push_str(&format!("Frequency{}={frequency}\r\n", index + 1));
        }
        text.push_str(&format!("[Qualities{suffix}]\r\n"));
        for index in 0..frequencies.len() {
            text.push_str(&format!("Quality{}=1.41\r\n", index + 1));
        }
    }
    text.push_str(&format!("[Gains]\r\n{gains}[Filters]\r\n{filters}"));
    text.push_str("[Configuration]\r\nHotKey=\r\n");
    text
}

#[test]
fn reads_peace_files() {
    let text = peace_file(
        "PreAmp=-10\r\nPreAmp1=-4\r\n",
        "Gain2=0\r\nGain8=10\r\nGain9=3\r\n",
        "Filter8=4\r\nFilter9=2\r\n",
    );
    let imported = import(&text).unwrap();
    assert_eq!(imported.used, 1);
    assert_eq!(imported.preamp, Some(-10.0));
    assert_eq!(imported.skipped, vec!["Filter9=2", "PreAmp1=-4"]);
    assert!(imported.gains[2] > 6.0, "{:?}", imported.gains);
    assert!(imported.gains[9].abs() < 1.0, "{:?}", imported.gains);

    let peaks = peace_file("", "Gain1=9.5\r\nGain4=3.5\r\nGain12=-3\r\n", "");
    let imported = import(&peaks).unwrap();
    assert_eq!(imported.used, 3);
    assert_eq!(imported.preamp, None);
    assert!(imported.gains[1] > 1.0, "{:?}", imported.gains);
    assert!(imported.gains[9] < -1.0, "{:?}", imported.gains);

    let graphic = peace_file("GraphicEQ=1\r\n", "Gain1=6\r\nGain2=6\r\n", "");
    let imported = import(&graphic).unwrap();
    assert_eq!(imported.used, 1);
    assert!(imported.gains[0] > 3.0, "{:?}", imported.gains);
}

#[test]
fn autoeq_graphic_line_keeps_its_level_as_preamp() {
    let text = "GraphicEQ: 20 -1.0; 60 -1.0; 200 -7.0; 20000 -7.0";
    let imported = import(text).unwrap();
    assert_eq!(imported.preamp, Some(-7.0));
    assert!(imported.gains[0] > 3.0, "{:?}", imported.gains);
}

#[test]
fn rejects_text_without_filters() {
    assert!(import("hello\nPreamp: -3 dB").is_err());
    assert!(import("").is_err());
}

#[test]
fn decodes_utf16_and_bom() {
    let mut utf16 = vec![0xFF, 0xFE];
    utf16.extend("Preamp: -1 dB".encode_utf16().flat_map(u16::to_le_bytes));
    assert_eq!(decode(&utf16), "Preamp: -1 dB");
    assert_eq!(decode(b"\xEF\xBB\xBFPreamp"), "Preamp");
}
