#![deny(clippy::unwrap_used)]
#![deny(clippy::expect_used)]
#![deny(clippy::panic)]

use clap::Parser;
use eframe::egui;
use hirecraft_app::{resolve_db, run_smoke_checks, HireCraftApp};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(
    name = "hirecraft-app",
    about = "Native egui desktop host for HireCraft"
)]
struct Args {
    #[arg(long)]
    smoke: bool,
    #[arg(long)]
    db: Option<PathBuf>,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();
    if args.smoke {
        return run_smoke_checks();
    }
    let app = HireCraftApp::open(resolve_db(args.db))?;
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1120.0, 760.0])
            .with_title("HireCraft - Hiring desk"),
        ..Default::default()
    };
    eframe::run_native(
        "HireCraft",
        native_options,
        Box::new(|cc| {
            craft_biz_ui::theme::install_fonts(&cc.egui_ctx);
            Ok(Box::new(app))
        }),
    )
    .map_err(|e| format!("Eframe runtime error: {e}").into())
}
