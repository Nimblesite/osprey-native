//! `osprey-native goldens` end to end ([NATIVE-GOLDENS]): real pictures of one window before and after its text
//! arrived, held to each other through the command a test or a script runs.

use std::path::Path;

fn goldens(words: &[&str]) -> Result<String, String> {
    let mut out = Vec::new();
    let arguments: Vec<String> = std::iter::once("goldens")
        .chain(words.iter().copied())
        .map(str::to_owned)
        .collect();
    osprey_native::run(&arguments, &mut out).map(|()| String::from_utf8(out).unwrap())
}

#[test]
fn new_screenshots_are_held_to_saved_ones_within_the_percentage_asked_for() {
    let saved = Path::new(env!("CARGO_MANIFEST_DIR")).join("../ferroui/probe/goldens/ferroui/macos");
    let root = std::env::temp_dir().join(format!("osprey-native-goldens-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let (shots, kept) = (root.join("shots"), root.join("kept"));
    std::fs::create_dir_all(&shots).unwrap();
    let started = saved.join("1-started.png");
    let shot = shots.join("window.png");
    let _ = std::fs::copy(&started, &shot).unwrap();
    let (shots, kept, shot) = (
        shots.to_str().unwrap(),
        kept.to_str().unwrap(),
        shot.to_str().unwrap(),
    );
    let golden = format!("{kept}/window.png");

    let why = goldens(&[shots, kept]).unwrap_err();
    assert_eq!(why, format!("window: no golden at {golden}"));
    assert_eq!(
        goldens(&[shots, kept, "--update"]).unwrap(),
        "window: golden saved\n"
    );
    let same = "window: 0.0000% of pixels differ (0 of 960000)\n";
    assert_eq!(goldens(&[shots, kept]).unwrap(), same);
    assert_eq!(
        goldens(&[shot, &golden, "--allow", "0", "--shade", "0"]).unwrap(),
        same
    );
    assert_eq!(
        goldens(&[shot, &golden, "--of-ink", "--allow", "0"]).unwrap(),
        "window: 0.0000% of drawn pixels differ (0 of 0)\n"
    );

    let _ = std::fs::copy(saved.join("3-loaded.png"), shot).unwrap();
    let why = goldens(&[shot, &golden]).unwrap_err();
    assert!(why.contains("more than the 0.1% allowed"), "{why}");
    assert!(Path::new(&format!("{shots}/window-diff.png")).is_file());
    assert!(goldens(&[shot, &golden, "--allow", "99.9%"])
        .unwrap()
        .starts_with("window: "));
    assert_eq!(
        goldens(&["--shade", "254", shot, &golden]).unwrap(),
        "window: 0.0071% of pixels differ (68 of 960000)
"
    );

    for (words, want) in [
        (&["--allow", "lots"][..], "--allow cannot be lots"),
        (
            &["--allow", "100"],
            "100 is not a percentage from 0 to below 100",
        ),
        (&["--shade", "256"], "--shade cannot be 256"),
        (
            &["--shade", "255"],
            "a shade of 255 allows any colour; use 0 to 254",
        ),
        (&["--shade"], "--shade needs a value"),
    ] {
        assert_eq!(
            goldens(&[&[shot, &golden], words].concat()).unwrap_err(),
            want
        );
    }
    for words in [&[][..], &[shot], &[shot, &golden, "more"]] {
        assert!(goldens(words).unwrap_err().starts_with("usage:"));
    }
    std::fs::remove_dir_all(root).unwrap();
}
