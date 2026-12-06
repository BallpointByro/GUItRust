// main.rs
// Uses AI for basic structure (setting up window, etc)
// My code is what you see on the screen

use iced::widget::{button, container, float, stack, text, text_editor, text_input};
use iced::{Element, Length, Size, Vector, window};
use pyo3::prelude::*;
use rfd::FileDialog;

// Version Control & Label
// d = Development Build
// r = Release
const VERSION: &str = "GUI(t) 0.3r";

// Links
const GITHUB: &str = "https://github.com/BallpointByro/GUItRust";
const WEBSITE: &str = "https://BallpointByro.github.io/GUIt";
const ISSUE: &str = "https://github.com/BallpointByro/GUItRust/issues/new";

pub fn main() -> iced::Result {
    iced::application(State::default, update, view)
        .title("GUIt")
        .window(window::Settings {
            size: Size::new(395.0, 310.0),
            resizable: false,
            ..window::Settings::default()
        })
        .run()
}

// 1. State holds your Entry text and Label text
struct State {
    repo_search: String,
    repo_url: String,
    commit_title: String,
    commit_message: text_editor::Content,
}

impl Default for State {
    fn default() -> Self {
        Self {
            repo_search: String::new(),
            repo_url: String::new(),
            commit_title: String::new(),
            commit_message: text_editor::Content::new(),
        }
    }
}

// 2. Messages for typing in the entry and clicking the button
#[derive(Debug, Clone)]
enum Message {
    RepositoryDirectoryChanged(String),
    RepositoryUrlChanged(String),
    CommitTitleChanged(String),
    CommitMessageEdited(text_editor::Action),
    CloneClicked,
    PullClicked,
    IssueClicked,
    GithubClicked,
    WebsiteClicked,
    QuitClicked,
    PushClicked,
    SearchClicked,
}

// 3. Update routes events to state changes or your dummy function
fn update(state: &mut State, message: Message) {
    match message {
        Message::RepositoryDirectoryChanged(new_text) => {
            state.repo_search = new_text;
        }
        Message::RepositoryUrlChanged(url) => {
            state.repo_url = url;
        }
        Message::CommitTitleChanged(new_text) => {
            state.commit_title = new_text;
        }
        Message::CommitMessageEdited(action) => {
            state.commit_message.perform(action);
        }
        Message::CloneClicked => {
            let directory = state.repo_search.trim();
            let url = state.repo_url.trim();

            if directory.is_empty() || url.is_empty() {
                eprintln!("Select a destination directory and enter a repository URL.");
            } else if let Err(err) = python_clone(directory, url) {
                eprintln!("Python clone failed: {err}");
            }
        }
        Message::PullClicked => {
            let directory = state.repo_search.trim();

            if directory.is_empty() {
                eprintln!("Select a repository directory first.");
            } else if let Err(err) = python_pull(directory) {
                eprintln!("Python pull failed: {err}");
            }
        }
        Message::IssueClicked => {
            println!("Issue Clicked");
            if webbrowser::open(ISSUE).is_ok() {
                println!("Issue link: {} - Opened Successfully!", ISSUE);
            }
        }
        Message::GithubClicked => {
            println!("GitHub Clicked");
            if webbrowser::open(GITHUB).is_ok() {
                println!("GitHub link: {} - Opened Successfully!", GITHUB);
            }
        }
        Message::WebsiteClicked => {
            println!("Website Clicked");
            if webbrowser::open(WEBSITE).is_ok() {
                println!("Website link: {} - Opened Successfully!", WEBSITE);
            }
        }
        Message::QuitClicked => {
            println!("Quit Clicked");
            std::process::exit(0);
        }
        Message::PushClicked => {
            let directory = state.repo_search.trim();
            let title = state.commit_title.trim();
            let body = state.commit_message.text();
            let commit_message = format!("{title} - {body}");

            if directory.is_empty() {
                eprintln!("Select a repository directory first.");
            } else if title.is_empty() {
                eprintln!("Enter a commit title first.");
            } else if let Err(err) = python_push(directory, &commit_message) {
                eprintln!("Python push failed: {err}");
            }
        }
        Message::SearchClicked => {
            println!("Search Clicked");

            if let Some(folder) = FileDialog::new().set_directory("~").pick_folder() {
                state.repo_search = folder.to_string_lossy().into_owned();
            }
        }
    }
}

fn back_module<'py>(py: Python<'py>) -> PyResult<Bound<'py, PyModule>> {
    let sys = PyModule::import(py, "sys")?;
    sys.getattr("path")?
        .call_method1("insert", (0, env!("CARGO_MANIFEST_DIR")))?;

    PyModule::import(py, "back")
}

fn python_push(directory: &str, message: &str) -> PyResult<()> {
    Python::attach(|py| {
        back_module(py)?
            .getattr("push")?
            .call1((directory, message))?;
        Ok(())
    })
}

fn python_pull(directory: &str) -> PyResult<()> {
    Python::attach(|py| {
        back_module(py)?.getattr("pull")?.call1((directory,))?;
        Ok(())
    })
}

fn python_clone(directory: &str, url: &str) -> PyResult<()> {
    Python::attach(|py| {
        back_module(py)?.getattr("clone")?.call1((directory, url))?;
        Ok(())
    })
}

// Helper function to place any widget at exact (x, y) coordinates
fn place_at<'a>(widget: impl Into<Element<'a, Message>>, x: f32, y: f32) -> Element<'a, Message> {
    float(widget)
        .translate(move |_bounds, _viewport| Vector::new(x, y))
        .into()
}

// 4. View places the Entry, Button, and Label at specific (x, y) points
fn view(state: &State) -> Element<'_, Message> {
    let background = container("").width(Length::Fill).height(Length::Fill);

    let version_label = place_at(text(VERSION), 285.0, 120.0);

    // Clone Button
    let clone_button = place_at(button("Clone").on_press(Message::CloneClicked), 270.0, 1.0);

    // Pull Button
    let pull_button = place_at(button("Pull").on_press(Message::PullClicked), 340.0, 1.0);

    // Issue Button
    let issue_text = place_at(text("Bug Report: "), 270.0, 35.0);

    let issue_button = place_at(
        button("Open Issue").on_press(Message::IssueClicked),
        270.0,
        60.0,
    );

    // Quit Button
    let quit_button = place_at(button("Quit").on_press(Message::QuitClicked), 5.0, 270.0);

    // Push Button
    let push_button = place_at(button("Push").on_press(Message::PushClicked), 330.0, 270.0);

    /////////////////////
    // Repository Search
    //////////////////
    let repository_directory_label = place_at(text("Repository Directory Location: "), 5.0, 2.0);

    let repository_directory_entry = place_at(
        text_input("Use Search Button", &state.repo_search)
            .on_input(Message::RepositoryDirectoryChanged)
            .width(150),
        5.0,
        25.0,
    );

    let repository_url_entry = place_at(
        text_input("Repository URL to clone", &state.repo_url)
            .on_input(Message::RepositoryUrlChanged)
            .width(250),
        5.0,
        60.0,
    );

    let search_button = place_at(
        button("Search").on_press(Message::SearchClicked),
        160.0,
        25.0,
    );

    let github_button = place_at(
        button("GitHub").on_press(Message::GithubClicked),
        110.0,
        270.0,
    );

    let website_button = place_at(
        button("Website").on_press(Message::WebsiteClicked),
        200.0,
        270.0,
    );

    ///////////////////////////
    // Commit Title & Message
    ////////////////////////
    let commit_title_label = place_at(text("Commit Title:"), 5.0, 95.0);

    let commit_title_entry = place_at(
        text_input("Commit Title...", &state.commit_title)
            .on_input(Message::CommitTitleChanged)
            .width(250),
        5.0,
        120.0,
    );

    let commit_message_label = place_at(text("Commit Message:"), 5.0, 155.0);

    let commit_message_entry = place_at(
        text_editor(&state.commit_message)
            .placeholder("Commit Overview...")
            .on_action(Message::CommitMessageEdited)
            .width(385)
            .height(Length::Fixed(85.0))
            .padding(8),
        5.0,
        180.0,
    );

    stack![
        background,
        version_label,
        clone_button,
        pull_button,
        issue_button,
        quit_button,
        push_button,
        repository_directory_entry,
        repository_directory_label,
        repository_url_entry,
        search_button,
        github_button,
        website_button,
        issue_text,
        commit_title_label,
        commit_title_entry,
        commit_message_label,
        commit_message_entry,
    ]
    .into()
}
