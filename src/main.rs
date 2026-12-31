#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use easypeek::{
    config::{self, Config},
    consent::{self, Record},
    consent_window, hook, ui, win,
};
use std::path::PathBuf;
use std::process::ExitCode;

const FAILED: u8 = 1;
/// Kullanıcı sözleşmeyi kabul etmedi.
const REJECTED: u8 = 3;

fn main() -> ExitCode {
    if !win::harden_dll_search() {
        return ExitCode::from(FAILED);
    }
    if !win::claim_single_instance() {
        win::ask_running_copy_to_show();
        return ExitCode::SUCCESS;
    }
    let read_only = win::run_as_admin();
    let appdata = std::env::var_os("APPDATA").map(PathBuf::from);
    // Bundan önce hiçbir şey okunmaz, yazılmaz ve dinlenmez. Atlatan bir seçenek yoktur.
    if !agreed(appdata.as_deref(), read_only) {
        return ExitCode::from(REJECTED);
    }

    let exe = std::env::current_exe().unwrap_or_default();
    let path = config::location(exe.parent().unwrap_or(&exe), appdata.as_deref());
    let (config, error) = Config::load(&path);
    if error.is_some() && !read_only {
        config::set_aside(&path);
    }
    let hidden = std::env::args().skip(1).any(|a| a == "--gizli");
    let (handle, events) = hook::start(config.clone());
    match ui::run(ui::Start { config, path, error, handle, events, hidden, read_only }) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            win::message(&format!(
                "EasyPeek penceresi açılamadı. Ekran kartı sürücünü güncelle ve yeniden dene.\n\n{e}"
            ));
            ExitCode::from(FAILED)
        }
    }
}

fn agreed(appdata: Option<&std::path::Path>, read_only: bool) -> bool {
    let path = consent::path(appdata);
    if path.as_deref().is_some_and(consent::given) {
        return true;
    }
    let Some(lang) = consent_window::ask() else { return false };
    if let Some(p) = path.filter(|_| !read_only) {
        // Yazılamazsa bu oturum yine geçerlidir, sonraki açılışta yeniden sorulur.
        if let Err(e) = consent::store(&p, &Record::new(lang)) {
            win::message(&format!("Onayın kaydedilemedi, sonraki açılışta yeniden sorulacak: {e}"));
        }
    }
    true
}
