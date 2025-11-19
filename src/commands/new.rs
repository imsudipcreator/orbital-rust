use spinoff::{Spinner, spinners, Color};
use colored::*;
use std::fs;

pub fn run(folder: String) {
    let mut spinner = Spinner::new(
        spinners::Dots,
        format!("Creating project {}...", folder.green()),
        Color::Cyan,
    );

    // Simulate work
    std::thread::sleep(std::time::Duration::from_secs(2));

    fs::create_dir_all(&folder).unwrap();

    spinner.success(&format!("Project {} created!", folder.green()));
}