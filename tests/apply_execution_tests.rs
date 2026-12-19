use skeletor::{apply_config, apply_config_with_options, ApplyOptions, SkeletorConfig};
use std::{fs, process::Command};
use tempfile::tempdir;

fn config() -> SkeletorConfig {
    SkeletorConfig::from_yaml_str("directories:\n  sub:\n    hello.txt: hello\n").unwrap()
}

#[test]
fn actual_directory_creation_and_replay() {
    let fixture = tempdir().unwrap();
    let root = fixture.path().join("new-root");
    let first = apply_config(&config(), &root, false, false).unwrap();
    assert_eq!(first.files_created, 1);
    assert_eq!(first.dirs_created, 2); // output root plus sub
    let second = apply_config(&config(), &root, false, false).unwrap();
    assert_eq!((second.files_created, second.dirs_created), (0, 0));
    assert_eq!(
        fs::read_to_string(root.join("sub/hello.txt")).unwrap(),
        "hello"
    );
}

#[test]
fn implicit_parent_directories_count_once() {
    let fixture = tempdir().unwrap();
    let c = SkeletorConfig::from_yaml_str("directories:\n  deep/nested/file: content\n").unwrap();
    let first = apply_config(&c, fixture.path(), false, false).unwrap();
    assert_eq!((first.files_created, first.dirs_created), (1, 2));
    let replay = apply_config(&c, fixture.path(), false, false).unwrap();
    assert_eq!((replay.files_created, replay.dirs_created), (0, 0));
}

#[test]
fn obstructed_directory_is_error_in_apply_and_preview() {
    let fixture = tempdir().unwrap();
    fs::write(fixture.path().join("sub"), "sentinel").unwrap();
    for dry_run in [false, true] {
        assert!(apply_config(&config(), fixture.path(), false, dry_run).is_err());
    }
    assert_eq!(
        fs::read_to_string(fixture.path().join("sub")).unwrap(),
        "sentinel"
    );
}

#[test]
fn directory_is_not_silently_skipped_as_existing_file() {
    let fixture = tempdir().unwrap();
    fs::create_dir_all(fixture.path().join("sub/hello.txt")).unwrap();
    assert!(apply_config(&config(), fixture.path(), false, false).is_err());
    assert!(fixture.path().join("sub/hello.txt").is_dir());
}

#[test]
fn cli_failure_is_nonzero() {
    let fixture = tempdir().unwrap();
    let out = fixture.path().join("out");
    fs::create_dir(&out).unwrap();
    fs::write(out.join("sub"), "obstruction").unwrap();
    let template = fixture.path().join("template.yml");
    fs::write(&template, "directories:\n  sub:\n    hello.txt: hello\n").unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_skeletor"))
        .args([
            "apply",
            template.to_str().unwrap(),
            "-o",
            out.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(!String::from_utf8_lossy(&output.stdout).contains("Successfully generated"));
}

#[cfg(unix)]
mod links {
    use super::*;
    use std::os::unix::fs::symlink;

    #[test]
    fn internal_directory_link_and_explicit_root_alias_work() {
        let fixture = tempdir().unwrap();
        let root = fixture.path().join("root");
        fs::create_dir_all(root.join("actual")).unwrap();
        symlink(root.join("actual"), root.join("sub")).unwrap();
        let alias = fixture.path().join("alias");
        symlink(&root, &alias).unwrap();
        let result = apply_config(&config(), &alias, false, false).unwrap();
        assert_eq!((result.files_created, result.dirs_created), (1, 0));
        assert_eq!(
            fs::read_to_string(root.join("actual/hello.txt")).unwrap(),
            "hello"
        );
        assert!(fs::symlink_metadata(root.join("sub"))
            .unwrap()
            .file_type()
            .is_symlink());
    }

    #[test]
    fn external_directory_link_requires_opt_in() {
        let fixture = tempdir().unwrap();
        let root = fixture.path().join("root");
        let other = fixture.path().join("other");
        fs::create_dir(&root).unwrap();
        fs::create_dir(&other).unwrap();
        symlink(&other, root.join("sub")).unwrap();
        for dry_run in [false, true] {
            assert!(apply_config(&config(), &root, false, dry_run).is_err());
            assert!(!other.join("hello.txt").exists());
        }
        let result = apply_config_with_options(
            &config(),
            &root,
            ApplyOptions {
                allow_external_symlinks: true,
                ..ApplyOptions::default()
            },
        )
        .unwrap();
        assert_eq!(result.files_created, 1);
        assert_eq!(
            fs::read_to_string(other.join("hello.txt")).unwrap(),
            "hello"
        );
    }

    #[test]
    fn external_file_link_is_not_overwritten_by_default() {
        let fixture = tempdir().unwrap();
        let root = fixture.path().join("root");
        fs::create_dir_all(root.join("sub")).unwrap();
        let target = fixture.path().join("sentinel");
        fs::write(&target, "original").unwrap();
        symlink(&target, root.join("sub/hello.txt")).unwrap();
        assert!(apply_config(&config(), &root, true, false).is_err());
        assert_eq!(fs::read_to_string(&target).unwrap(), "original");
        apply_config_with_options(
            &config(),
            &root,
            ApplyOptions {
                overwrite: true,
                allow_external_symlinks: true,
                ..ApplyOptions::default()
            },
        )
        .unwrap();
        assert_eq!(fs::read_to_string(&target).unwrap(), "hello");
    }

    #[test]
    fn dangling_link_does_not_create_its_target_even_with_opt_in() {
        let fixture = tempdir().unwrap();
        let root = fixture.path().join("root");
        fs::create_dir_all(root.join("sub")).unwrap();
        let target = fixture.path().join("absent");
        symlink(&target, root.join("sub/hello.txt")).unwrap();
        for allow in [false, true] {
            assert!(apply_config_with_options(
                &config(),
                &root,
                ApplyOptions {
                    allow_external_symlinks: allow,
                    ..ApplyOptions::default()
                }
            )
            .is_err());
            assert!(!target.exists());
        }
    }

    #[test]
    fn missing_intermediate_path_beneath_external_link_is_rejected() {
        let fixture = tempdir().unwrap();
        let root = fixture.path().join("root");
        let outside = fixture.path().join("outside");
        fs::create_dir(&root).unwrap();
        fs::create_dir(&outside).unwrap();
        symlink(&outside, root.join("sub")).unwrap();
        let c = SkeletorConfig::from_yaml_str("directories:\n  sub/missing/deep/file: content\n")
            .unwrap();
        assert!(apply_config(&c, &root, false, false).is_err());
        assert!(!outside.join("missing").exists());
    }

    #[test]
    fn cli_explicit_external_link_opt_in() {
        let fixture = tempdir().unwrap();
        let root = fixture.path().join("root");
        let outside = fixture.path().join("outside");
        fs::create_dir(&root).unwrap();
        fs::create_dir(&outside).unwrap();
        symlink(&outside, root.join("sub")).unwrap();
        let template = fixture.path().join("template.yml");
        fs::write(&template, "directories:\n  sub:\n    hello.txt: hello\n").unwrap();
        let command = |allow: bool| {
            let mut cmd = Command::new(env!("CARGO_BIN_EXE_skeletor"));
            cmd.args([
                "apply",
                template.to_str().unwrap(),
                "-o",
                root.to_str().unwrap(),
            ]);
            if allow {
                cmd.arg("--allow-external-symlinks");
            }
            cmd.output().unwrap()
        };
        assert!(!command(false).status.success());
        assert!(!outside.join("hello.txt").exists());
        assert!(command(true).status.success());
        assert_eq!(
            fs::read_to_string(outside.join("hello.txt")).unwrap(),
            "hello"
        );
    }
}
