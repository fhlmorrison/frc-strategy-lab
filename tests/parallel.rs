use std::{fs, process::Command};

#[test]
fn worker_count_preserves_replay_and_csv() {
    let root = std::env::temp_dir().join(format!(
        "frcsim-test-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&root).unwrap();
    let path = root.join("test.game");
    let season = include_str!("../games/2025.game").replace("match 15 135", "match 2 16");
    fs::write(&path, season).unwrap();
    let run = |threads: &str| {
        let dir = root.join(threads);
        fs::create_dir(&dir).unwrap();
        let output = Command::new(env!("CARGO_BIN_EXE_frcsim"))
            .current_dir(&dir)
            .env("FRCSIM_THREADS", threads)
            .arg(&path)
            .args(["2", "42"])
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let saved = fs::read_dir(dir.join("replays"))
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .path();
        let files = ["match.txt", "trace.csv", "results.csv"]
            .map(|name| fs::read(saved.join(name)).unwrap());
        assert_eq!(files[2], output.stdout);
        files
    };
    let one = run("1");
    let many = run("4");
    fs::remove_dir_all(root).unwrap();
    assert!(one == many, "worker count changed saved replay or results");
}
