#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod json;
mod math;
mod server;
mod solvers;

use std::env;
use std::path::PathBuf;
use std::process::Command;

fn find_chromium_browser() -> Option<PathBuf> {
    let mut candidates = Vec::new();
    if let Ok(pf86) = env::var("ProgramFiles(x86)") {
        candidates.push(PathBuf::from(&pf86).join(r"Microsoft\Edge\Application\msedge.exe"));
        candidates.push(PathBuf::from(&pf86).join(r"Google\Chrome\Application\chrome.exe"));
    }
    if let Ok(pf) = env::var("ProgramFiles") {
        candidates.push(PathBuf::from(&pf).join(r"Microsoft\Edge\Application\msedge.exe"));
        candidates.push(PathBuf::from(&pf).join(r"Google\Chrome\Application\chrome.exe"));
    }
    if let Ok(la) = env::var("LOCALAPPDATA") {
        candidates.push(PathBuf::from(&la).join(r"Google\Chrome\Application\chrome.exe"));
    }
    candidates.into_iter().find(|p| p.exists())
}

fn main() {
    let args: Vec<String> = env::args().collect();

    // CLI evaluation mode: mycalc-rust.exe --eval "√(9) + 1/2"
    if args.len() >= 3 && args[1] == "--eval" {
        let env_math = math::EvalEnv::default();
        match math::evaluate_expression(&args[2], &env_math) {
            Ok(math::EvalResult::Real { value, exact }) => {
                let s = exact
                    .map(|e| e.display_text())
                    .unwrap_or_else(|| math::format_decimal(value, 10));
                println!("{}", s);
            }
            Ok(math::EvalResult::Complex(c)) => {
                println!("{}", math::format_complex(c, true, false, math::AngleUnit::Deg));
            }
            Ok(math::EvalResult::DivRem { q, r }) => println!("Q = {}, R = {}", q, r),
            Err(e) => {
                eprintln!("{}", e);
                std::process::exit(1);
            }
        }
        return;
    }

    // Headless server mode: mycalc-rust.exe --serve 8780
    if args.len() >= 2 && args[1] == "--serve" {
        let port: u16 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(8780);
        match server::start_server(port) {
            Ok((bound, handle)) => {
                println!("MYCALC Rust server running at http://127.0.0.1:{}/", bound);
                let _ = handle.join();
            }
            Err(e) => {
                eprintln!("Cannot start server: {}", e);
                std::process::exit(1);
            }
        }
        return;
    }

    // Default: standalone desktop app window backed by embedded Rust engine
    let Ok((port, _handle)) = server::start_server(0) else {
        return;
    };
    let url = format!("http://127.0.0.1:{}/", port);

    if let Some(browser) = find_chromium_browser() {
        let profile_dir = env::var("LOCALAPPDATA")
            .map(|p| PathBuf::from(p).join("MYCALC-Rust").join("profile"))
            .unwrap_or_else(|_| env::temp_dir().join("mycalc-rust-profile"));
        let _ = std::fs::create_dir_all(&profile_dir);

        if let Ok(mut child) = Command::new(browser)
            .arg(format!("--app={}", url))
            .arg("--window-size=430,820")
            .arg(format!("--user-data-dir={}", profile_dir.display()))
            .arg("--no-first-run")
            .arg("--no-default-browser-check")
            .arg("--disable-features=TranslateUI")
            .spawn()
        {
            let _ = child.wait();
        }
    } else {
        let _ = Command::new("cmd").args(["/C", "start", "", &url]).spawn();
        std::thread::sleep(std::time::Duration::from_secs(3600));
    }
}
