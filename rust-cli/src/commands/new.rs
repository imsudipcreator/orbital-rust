use colored::*;
use inquire::Select;
use reqwest::Client;
use serde::Deserialize;
use spinoff::{Color, Spinner, spinners};
use std::fs;
use std::path::Path;
use std::process;

#[derive(Debug, Deserialize)]
pub struct ProjectFile {
    pub path: String,
    pub content: String,
}

#[derive(Debug, Deserialize)]
pub struct ApiResponse {
    pub folder_name: String,
    pub description: String,
    pub files: Vec<ProjectFile>,
    pub setup_commands: Vec<String>,
}

pub async fn run(query: String) {
    let client = Client::new();

    let tech_stack: Vec<&str> = vec!["react", "vanilla"];

    let choice = Select::new(
        "Which tech stack you wanna use for this project:",
        tech_stack,
    )
    .prompt();

    let mut tech = String::new();
    match choice {
        Ok(choice) => {
            println!("Creating project with {} js", choice.green());
            tech.push_str(choice);
        }
        Err(_) => {
            println!("Something went wrong!");
            process::exit(1)
        }
    }

    let url = format!(
        "https://orbital-rust.onrender.com/chat?query={}&tech={}",
        query, tech
    );

    println!("{url}");

    let mut spinner = Spinner::new(
        spinners::Dots,
        format!("Sending query: {}...", query.green()),
        Color::Cyan,
    );

    let res = client.get(&url).send().await.unwrap();
    if res.status().is_success() {
        spinner.success("Project created successfully");
    } else {
        spinner.fail("Failed to create project");
        process::exit(1);
    }

    let body = res.text().await.unwrap();

    let data: ApiResponse = serde_json::from_str(&body).unwrap();

    println!("Project Title: {}", &data.folder_name);
    println!("Project Description: {}", &data.description);
    write_project_to_disk(&data).await;
}

async fn write_project_to_disk(data: &ApiResponse) {
    let root = &data.folder_name;
    let mut spinner = Spinner::new(
        spinners::Dots,
        format!("Writing {} to disk...", &root.green()),
        Color::Cyan,
    );

    for file in &data.files {
        let file_path = Path::new(root).join(&file.path);

        if let Some(dir) = file_path.parent() {
            fs::create_dir_all(dir).unwrap();
        }

        fs::write(file_path, &file.content).unwrap();
    }

    spinner.success(&format!("{} created successfully!", &root.green()));

    for command in &data.setup_commands {
        println!("{}", &command.green());
    }
}
