//! Screenshots held to saved goldens end to end ([NATIVE-GOLDENS]): real PNG files on disk, every allowance edge,
//! every way a picture fails, and the picture of differences read back.

use osprey_goldens::{check, check_all, compare, Allowance, Difference, Verdict};
use png::ColorType;
use std::path::{Path, PathBuf};

/// A fresh folder for one test.
fn folder(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("osprey-goldens-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(&path).unwrap();
    path
}

/// Saves `bytes` as a picture of `width` pixels a row.
fn save(path: &Path, width: u32, color: ColorType, bytes: &[u8]) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let height = u32::try_from(bytes.len() / color.samples()).unwrap() / width;
    let mut encoder = png::Encoder::new(std::fs::File::create(path).unwrap(), width, height);
    encoder.set_color(color);
    encoder
        .write_header()
        .unwrap()
        .write_image_data(bytes)
        .unwrap();
}

/// A 100 by 100 picture in one colour, with the first `changed` pixels from the third row a shade `by` lighter.
fn flat(changed: usize, by: u8) -> Vec<u8> {
    let pixel = |index: usize| {
        if (200..200 + changed).contains(&index) {
            [40, 80 + by, 120]
        } else {
            [40, 80, 120]
        }
    };
    (0..10_000).flat_map(pixel).collect()
}

/// The report `all` answers when each of `names` has its line from `says`.
fn report(names: &[String], says: impl Fn(&str) -> String) -> String {
    names
        .iter()
        .map(|name| says(name))
        .collect::<Vec<_>>()
        .join("\n")
}

fn pixels(path: &Path) -> Vec<u8> {
    let mut reader = png::Decoder::new(std::io::BufReader::new(std::fs::File::open(path).unwrap()))
        .read_info()
        .unwrap();
    let mut bytes = vec![0; reader.output_buffer_size().unwrap()];
    let _ = reader.next_frame(&mut bytes).unwrap();
    bytes
}

#[test]
fn a_shot_passes_up_to_the_allowed_percentage_and_fails_one_pixel_above_it() {
    let root = folder("percent");
    let (shot, golden, diff) = (
        root.join("shot.png"),
        root.join("goldens/shot.png"),
        root.join("shot-diff.png"),
    );
    save(&golden, 100, ColorType::Rgb, &flat(0, 0));
    // Of 10,000 pixels, one percent is 100, a tenth of a percent is 10 and a hundredth is 1.
    for (percent, changed, passes) in [
        (0.0, 0, true),
        (0.0, 1, false),
        (0.01, 1, true),
        (0.01, 2, false),
        (0.1, 10, true),
        (0.1, 11, false),
        // No decimal fraction is exact in binary, so the edge itself must still pass.
        (0.29, 29, true),
        (0.29, 30, false),
        (0.57, 57, true),
        (0.57, 58, false),
        (1.0, 100, true),
        (1.0, 101, false),
        (50.0, 5_000, true),
        (50.0, 5_001, false),
        (99.9, 9_800, true),
    ] {
        let _ = std::fs::remove_file(&diff);
        save(&shot, 100, ColorType::Rgb, &flat(changed, 5));
        let answer = check(&shot, &golden, &Allowance::new(percent, 4).unwrap(), false);
        assert_eq!(
            answer.is_ok(),
            passes,
            "{changed} pixels at {percent}%: {answer:?}"
        );
        assert_eq!(diff.exists(), !passes, "{changed} pixels at {percent}%");
        let words = answer.unwrap_or_else(|why| why);
        assert!(words.contains(&format!("({changed} of 10000)")), "{words}");
    }
    assert_eq!(
        (Allowance::default().percent(), Allowance::default().shade()),
        (0.1, 4)
    );
    let default = |changed| {
        save(&shot, 100, ColorType::Rgb, &flat(changed, 5));
        check(&shot, &golden, &Allowance::default(), false)
    };
    assert_eq!(
        default(10).unwrap(),
        "shot: 0.1000% of pixels differ (10 of 10000)"
    );
    assert_eq!(
        default(150).unwrap_err(),
        format!(
            "shot: 1.5000% of pixels differ (150 of 10000), more than the 0.1% allowed; worst channel 5 of 255 off, \
             inside 0,2 to 99,3; see {}",
            diff.display()
        )
    );
    let marked = pixels(&diff);
    let red = marked
        .as_chunks::<3>()
        .0
        .iter()
        .filter(|pixel| **pixel == [255, 0, 0])
        .count();
    assert_eq!(red, 150, "each differing pixel is red");
    assert_eq!(marked[..3], [202, 212, 222], "every other one is faded");
    for nonsense in [-0.1, 100.0, 250.0, f64::NAN, f64::INFINITY] {
        assert!(Allowance::new(nonsense, 4)
            .unwrap_err()
            .ends_with("is not a percentage from 0 to below 100"));
    }
    assert_eq!(Allowance::new(0.1, 254).unwrap().shade(), 254);
    assert_eq!(
        Allowance::new(0.1, 255).unwrap_err(),
        "a shade of 255 allows any colour; use 0 to 254"
    );
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn a_channel_counts_only_beyond_its_allowed_shade_whatever_holds_the_colour() {
    let root = folder("shade");
    let (a, b) = (root.join("a.png"), root.join("b.png"));
    let found = |left: (ColorType, &[u8]), right: (ColorType, &[u8]), shade| {
        save(&a, 2, left.0, left.1);
        save(&b, 2, right.0, right.1);
        compare(
            (&a, &std::fs::read(&a).unwrap()),
            (&b, &std::fs::read(&b).unwrap()),
            shade,
        )
        .unwrap()
    };
    let drawn = |differing, worst, area, inked| {
        Verdict::Compared(Difference {
            total: 4,
            differing,
            worst,
            area,
            inked,
        })
    };
    // Here a pixel is drawn exactly when it differs, apart from the faded picture below.
    let apart = |differing, worst, area| drawn(differing, worst, area, differing);
    let plain = [10; 12];
    for channel in 0..3 {
        let mut other = plain;
        other[9 + channel] = 16;
        for (shade, want) in [
            (5, apart(1, 6, Some([1, 1, 1, 1]))),
            (6, apart(0, 6, None)),
            (255, apart(0, 6, None)),
        ] {
            assert_eq!(
                found((ColorType::Rgb, &plain), (ColorType::Rgb, &other), shade),
                want,
                "channel {channel}"
            );
            assert_eq!(
                found((ColorType::Rgb, &other), (ColorType::Rgb, &plain), shade),
                want,
                "channel {channel}"
            );
        }
    }
    // Opaque RGB, RGBA and grey are one picture; a faded one is not.
    let solid = [10, 10, 10, 255].repeat(4);
    assert_eq!(
        found((ColorType::Rgb, &plain), (ColorType::Rgba, &solid), 0),
        apart(0, 0, None)
    );
    assert_eq!(
        found(
            (ColorType::Grayscale, &[10; 4]),
            (ColorType::Rgb, &plain),
            0
        ),
        apart(0, 0, None)
    );
    assert_eq!(
        found(
            (ColorType::GrayscaleAlpha, &[10, 255].repeat(4)),
            (ColorType::Rgba, &solid),
            0
        ),
        apart(0, 0, None)
    );
    let mut faded = solid.clone();
    faded[3] = 55;
    assert_eq!(
        found((ColorType::Rgba, &solid), (ColorType::Rgba, &faded), 4),
        drawn(1, 200, Some([0, 0, 0, 0]), 4)
    );
    assert_eq!(
        found((ColorType::Rgb, &plain), (ColorType::Rgb, &plain), 0),
        apart(0, 0, None)
    );
    assert_eq!(
        found((ColorType::Rgb, &plain), (ColorType::Rgb, &[10; 18]), 255),
        Verdict::Resized((2, 2), (2, 3))
    );
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn a_missing_resized_damaged_or_unreadable_picture_fails_and_is_never_saved() {
    let root = folder("refused");
    let (shot, golden) = (root.join("shot.png"), root.join("goldens/shot.png"));
    let held = |update| check(&shot, &golden, &Allowance::new(99.0, 254).unwrap(), update);
    assert!(
        held(false)
            .unwrap_err()
            .starts_with(&shot.display().to_string()),
        "no shot was drawn"
    );
    save(&shot, 100, ColorType::Rgb, &flat(0, 0));
    assert_eq!(
        held(false).unwrap_err(),
        format!("shot: no golden at {}", golden.display())
    );
    assert!(!golden.exists(), "a comparison never writes a golden");
    assert_eq!(held(true).unwrap(), "shot: golden saved");
    assert_eq!(
        std::fs::read(&golden).unwrap(),
        std::fs::read(&shot).unwrap()
    );
    assert_eq!(
        held(false).unwrap(),
        "shot: 0.0000% of pixels differ (0 of 10000)"
    );
    save(&shot, 50, ColorType::Rgb, &flat(0, 0));
    assert_eq!(
        held(false).unwrap_err(),
        "shot: the shot is 50x200, the golden 100x100"
    );

    save(&shot, 100, ColorType::Rgb, &flat(5_000, 90));
    let good = std::fs::read(&shot).unwrap();
    let mut flipped = good.clone();
    let middle = flipped.len() / 2;
    flipped[middle] ^= 0xff;
    let saved = std::fs::read(&golden).unwrap();
    for (what, bytes) in [
        ("empty", &[][..]),
        ("cut", &good[..good.len() / 2]),
        ("flipped", &flipped),
        ("not a PNG", b"hello"),
    ] {
        std::fs::write(&shot, bytes).unwrap();
        assert!(held(false).is_err(), "{what} passed");
        assert!(held(true).is_err(), "{what} was saved");
        assert_eq!(
            std::fs::read(&golden).unwrap(),
            saved,
            "{what} replaced the golden"
        );
    }
    save(&shot, 100, ColorType::Rgb, &flat(0, 0));
    for (what, bytes) in [
        ("cut", &good[..good.len() / 2]),
        ("flipped", &flipped),
        ("not a PNG", b"hello"),
    ] {
        std::fs::write(&golden, bytes).unwrap();
        let why = held(false).unwrap_err();
        assert!(
            why.starts_with(&golden.display().to_string()),
            "a golden that is {what}: {why}"
        );
    }
    std::fs::write(&golden, b"").unwrap();
    std::fs::write(&shot, b"").unwrap();
    assert!(held(false).is_err(), "two empty files are not a match");
    // The same damage on both sides is still damage.
    for (what, bytes) in [("cut", &good[..good.len() / 2]), ("flipped", &flipped)] {
        std::fs::write(&golden, bytes).unwrap();
        std::fs::write(&shot, bytes).unwrap();
        assert!(held(false).is_err(), "two files {what} alike passed");
    }
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn a_folder_passes_only_when_every_shot_and_every_golden_has_its_pair() {
    let root = folder("folder");
    let (shots, goldens) = (root.join("shots"), root.join("goldens"));
    std::fs::create_dir_all(&shots).unwrap();
    let all = |update| check_all(&shots, &goldens, &Allowance::default(), update);
    assert_eq!(
        all(false).unwrap_err(),
        format!("{}: no shots to compare", shots.display())
    );
    assert_eq!(
        all(true).unwrap_err(),
        format!("{}: no shots to compare", shots.display())
    );
    let names: Vec<String> = (0..40).map(|index| format!("{index:02}")).collect();
    for name in &names {
        save(
            &shots.join(format!("{name}.png")),
            100,
            ColorType::Rgb,
            &flat(0, 0),
        );
    }
    std::fs::write(shots.join("01.access.txt"), "button").unwrap();
    assert_eq!(
        all(false).unwrap_err().lines().count(),
        40,
        "each shot without a golden is named"
    );
    assert_eq!(
        all(true).unwrap(),
        report(&names, |name| format!("{name}: golden saved"))
    );
    assert_eq!(
        all(false).unwrap(),
        report(&names, |name| format!(
            "{name}: 0.0000% of pixels differ (0 of 10000)"
        ))
    );

    save(&shots.join("07.png"), 100, ColorType::Rgb, &flat(11, 5));
    save(&shots.join("31.png"), 100, ColorType::Rgb, &flat(10, 5));
    std::fs::remove_file(shots.join("20.png")).unwrap();
    for _ in 0..2 {
        // The second run finds the first one's 07-diff.png and must not take it for a shot.
        let why = all(false).unwrap_err();
        let lines: Vec<&str> = why.lines().collect();
        assert_eq!(lines.len(), 2, "{why}");
        assert!(
            lines[0].starts_with("07: 0.1100% of pixels differ (11 of 10000)"),
            "{why}"
        );
        assert_eq!(
            lines[1],
            "20: no shot drew this golden; delete it if its test is gone"
        );
        assert!(shots.join("07-diff.png").is_file());
    }
    assert!(all(true)
        .unwrap_err()
        .starts_with("20: no shot drew this golden"));
    assert!(
        !shots.join("07-diff.png").exists(),
        "a saved golden leaves no picture of old differences"
    );
    std::fs::remove_file(goldens.join("20.png")).unwrap();
    assert_eq!(
        all(false).unwrap().lines().count(),
        39,
        "the updated goldens hold"
    );
    std::fs::write(shots.join("07-diff.png"), "old").unwrap();
    assert!(all(false).is_ok());
    assert!(
        !shots.join("07-diff.png").exists(),
        "a shot that passes leaves none either"
    );
    // A shot no comparison would open is refused, never skipped.
    save(&shots.join("loud.PNG"), 100, ColorType::Rgb, &flat(0, 0));
    assert_eq!(
        all(false).unwrap_err(),
        format!(
            "{}: name it .png, in small letters",
            shots.join("loud.PNG").display()
        )
    );
    std::fs::remove_dir_all(&shots).unwrap();
    assert!(all(false)
        .unwrap_err()
        .starts_with(&shots.display().to_string()));
    std::fs::remove_dir_all(root).unwrap();
}

#[cfg(unix)]
#[test]
fn a_folder_that_cannot_be_written_or_holds_an_interlaced_picture_is_reported() {
    use std::os::unix::fs::PermissionsExt;
    let root = folder("locked");
    let (shots, golden) = (root.join("shots"), root.join("golden.png"));
    let shot = shots.join("shot.png");
    save(&golden, 100, ColorType::Rgb, &flat(0, 0));
    save(&shot, 100, ColorType::Rgb, &flat(5_000, 90));
    let lock =
        |mode| std::fs::set_permissions(&shots, std::fs::Permissions::from_mode(mode)).unwrap();
    let held = |to: &Path, update| check(&shot, to, &Allowance::default(), update).unwrap_err();
    lock(0o555);
    assert!(held(&golden, false).starts_with(&shots.join("shot-diff.png").display().to_string()));
    assert!(held(&shots.join("golden.png"), true)
        .starts_with(&shots.join("golden.png").display().to_string()));
    assert!(held(&shots.join("deep/golden.png"), true).contains("deep/golden.png"));
    lock(0o755);
    // The header's last byte says the rows are interlaced; its checksum follows.
    let mut bytes = std::fs::read(&golden).unwrap();
    bytes[28] = 1;
    let mut sum = flate2::Crc::new();
    sum.update(&bytes[12..29]);
    bytes[29..33].copy_from_slice(&sum.sum().to_be_bytes());
    std::fs::write(&golden, &bytes).unwrap();
    assert!(held(&golden, false).ends_with("an interlaced picture is not a screenshot"));
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn a_share_of_ink_fails_a_sparse_shot_that_lost_what_it_draws_where_a_share_of_the_frame_passes_it()
{
    let root = folder("ink");
    let (shot, golden) = (root.join("shot.png"), root.join("golden.png"));
    // A 10 by 10 white frame with four dark pixels drawn on it, and the same frame with none, one, two or all four.
    let frame = |dark: usize| {
        let mut bytes = [255; 300].to_vec();
        for pixel in 0..dark {
            bytes[(44 + pixel) * 3..(45 + pixel) * 3].copy_from_slice(&[20, 20, 20]);
        }
        bytes
    };
    save(&golden, 10, ColorType::Rgb, &frame(4));
    let whole = Allowance::new(5.0, 16).unwrap();
    let inked = whole.of_ink();
    for (dark, frame_passes, ink_passes, says) in [
        // The same file is never unpacked, so it counts no pixels at all.
        (4, true, true, "0.0000% of drawn pixels differ (0 of 0)"),
        (3, true, false, "25.0000% of drawn pixels differ (1 of 4)"),
        (0, true, false, "100.0000% of drawn pixels differ (4 of 4)"),
    ] {
        save(&shot, 10, ColorType::Rgb, &frame(dark));
        assert_eq!(
            check(&shot, &golden, &whole, false).is_ok(),
            frame_passes,
            "{dark} drawn, share of the frame"
        );
        let held = check(&shot, &golden, &inked, false);
        assert_eq!(held.is_ok(), ink_passes, "{dark} drawn, share of ink");
        let words = held.unwrap_or_else(|problem| problem);
        assert!(words.contains(says), "{words}");
    }
    assert!(Allowance::new(30.0, 16).unwrap().of_ink().percent() > 29.0);
    save(&shot, 10, ColorType::Rgb, &frame(3));
    assert!(check(
        &shot,
        &golden,
        &Allowance::new(30.0, 16).unwrap().of_ink(),
        false
    )
    .is_ok());
    std::fs::remove_dir_all(root).unwrap();
}
