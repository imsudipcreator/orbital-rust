use spinoff::{Color, Spinner, spinners};

pub fn run() {
    let mut spinner = Spinner::new(
        spinners::BouncingBar,
        "Waking up orbital system...",
        Color::Yellow,
    );

    std::thread::sleep(std::time::Duration::from_secs(2));

    spinner.success("System is awake!");
}
