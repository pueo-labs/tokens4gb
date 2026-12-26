use std::{fs, process::Command};

#[test]
fn validates_an_image_and_rejects_trailing_bytes() {
    let tmp = std::env::temp_dir().join(format!("gb-layout-{}", std::process::id()));
    fs::create_dir(&tmp).unwrap();
    let path = tmp.join("test image.gb");
    let inspect = || {
        Command::new(env!("CARGO_BIN_EXE_rom"))
            .arg("inspect")
            .arg(&path)
            .output()
            .unwrap()
    };
    assert!(!inspect().status.success());
    let mut image = vec![0; 32768];
    image[0x14d] = 231;
    image[0x14f] = 231;
    fs::write(&path, &image).unwrap();
    let output = inspect();
    assert!(output.status.success());
    let report = String::from_utf8(output.stdout).unwrap();
    assert!(report.contains("0x4000..0x7fff"));
    assert!(report.contains("stock DMG boot unsupported"));
    image[0x104] = 1;
    image[0x14f] += 1;
    fs::write(&path, &image).unwrap();
    let output = inspect();
    assert!(
        String::from_utf8(output.stdout)
            .unwrap()
            .contains("boot compatibility unchecked")
    );
    image.push(0);
    fs::write(&path, image).unwrap();
    assert!(!inspect().status.success());
    assert!(
        !Command::new(env!("CARGO_BIN_EXE_rom"))
            .output()
            .unwrap()
            .status
            .success()
    );
    fs::remove_file(path).unwrap();
    fs::remove_dir(tmp).unwrap();
}
