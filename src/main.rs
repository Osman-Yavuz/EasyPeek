#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use easypeek::{config::Config, hook, ui, win};

fn main() -> eframe::Result {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let has = |a: &str| args.iter().any(|x| x == a);
    // "--devral": yönetici olarak yeniden açılırken eski kopyanın kapanmasını bekle.
    let mut tries = if has("--devral") { 30 } else { 1 };
    while !win::claim_single_instance() {
        tries -= 1;
        if tries == 0 {
            win::ask_running_copy_to_show();
            return Ok(());
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }

    let path = std::env::current_exe().unwrap_or_default().with_file_name("easypeek.toml");
    let (config, error) = match Config::load(&path) {
        Ok(c) => (c, None),
        Err(e) => (Config::default(), Some(e)),
    };
    let (handle, events) = hook::start(config.clone());
    ui::run(ui::Start { config, path, error, handle, events, hidden: has("--gizli") })
}
