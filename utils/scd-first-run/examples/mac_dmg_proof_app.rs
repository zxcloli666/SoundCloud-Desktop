#[cfg(target_os = "macos")]
fn main() {
    use std::fs;
    use std::path::PathBuf;
    use std::thread;
    use std::time::Duration;

    use scd_first_run::mac_ops::{MoveConfig, detect_live_context, execute_move};
    use scd_first_run::prefs::{load_prefs, save_prefs};

    let args: Vec<String> = std::env::args().collect();
    let data_dir = flag_value(&args, "--data-dir").expect("--data-dir required");
    let target_dir = flag_value(&args, "--target-dir").expect("--target-dir required");
    let bundle_name = flag_value(&args, "--bundle-name")
        .unwrap_or_else(|| "soundcloud-desktop-proof.app".to_owned());
    let bundle_id = flag_value(&args, "--bundle-id")
        .unwrap_or_else(|| "com.soundcloud.desktop.proof".to_owned());
    let marker = flag_value(&args, "--marker").expect("--marker required");
    let mode = flag_value(&args, "--mode").unwrap_or_else(|| "auto".to_owned());

    let exe = std::env::current_exe().expect("current_exe");
    let data_path = PathBuf::from(&data_dir);
    let target_path = PathBuf::from(&target_dir);

    if mode == "hold" {
        let ready = data_path.join("old-instance.pid");
        let _ = fs::create_dir_all(&data_path);
        let _ = fs::write(&ready, format!("{}\n{}", std::process::id(), exe.display()));
        thread::sleep(Duration::from_secs(30));
        return;
    }

    let config = MoveConfig {
        data_dir: data_path.clone(),
        target_dir: target_path.clone(),
        bundle_name,
        bundle_id,
        launch_args: args.clone(),
        allow_admin_prompt: false,
    };

    if mode == "dont-ask" {
        let mut prefs = load_prefs(&data_path);
        prefs.skip_move_to_applications = true;
        save_prefs(&data_path, &prefs).expect("save prefs");
        return;
    }

    if let Some(ctx) = detect_live_context(&exe, &config) {
        let mut stages = Vec::new();
        match execute_move(&ctx, &config, |st| stages.push(format!("{st:?}"))) {
            Ok(dest) => {
                let _ = fs::create_dir_all(&data_path);
                let _ = fs::write(
                    data_path.join("move-source.log"),
                    format!(
                        "pid={}\nsource={}\ndest={}\norigin={:?}\nneeds_admin={}\nstages={}\n",
                        std::process::id(),
                        ctx.source_bundle.display(),
                        dest.display(),
                        ctx.origin,
                        ctx.needs_admin,
                        stages.join(",")
                    ),
                );
                return;
            }
            Err(err) => {
                let _ = fs::create_dir_all(&data_path);
                let _ = fs::write(data_path.join("move-error.log"), format!("{err}\n"));
                std::process::exit(3);
            }
        }
    }

    let _ = fs::create_dir_all(&data_path);
    let _ = fs::write(
        marker,
        format!(
            "pid={}\nexe={}\ndata_dir={}\n",
            std::process::id(),
            exe.display(),
            data_dir
        ),
    );
}

#[cfg(target_os = "macos")]
fn flag_value(args: &[String], name: &str) -> Option<String> {
    let mut it = args.iter().skip(1);
    while let Some(arg) = it.next() {
        if arg == name {
            return it.next().cloned();
        }
    }
    None
}

#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!("runs on macOS only");
    std::process::exit(2);
}
