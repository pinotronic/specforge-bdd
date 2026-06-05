use std::sync::{Arc, Mutex};

use chrono::Utc;
use directories::ProjectDirs;
use iced::{Element, Task};
use specforge_bdd::{
    domain::{
        enums::SpecificationLevel,
        ids::ProjectId,
        project::{Project, ProjectSummary},
    },
    infrastructure::database::{
        connection, migrations, sqlite_project_repository::SqliteProjectRepository,
    },
    ports::project_repository::ProjectRepository,
};
use tracing::error;

use crate::ui::{
    components::{
        sidebar::sidebar,
        topbar::{SaveStatus, topbar},
    },
    message::Message,
    navigation::Screen,
    screens::{home::home_screen, project_form::project_form_screen},
};

pub struct AppState {
    pub screen: Screen,
    pub projects: Vec<ProjectSummary>,
    pub save_status: SaveStatus,
    pub form_name: String,
    pub form_level: SpecificationLevel,
    pub form_error: Option<String>,
    pub deleting: Option<ProjectId>,
    repository: SqliteProjectRepository,
}

impl Default for AppState {
    fn default() -> Self {
        let db_path = resolve_db_path();
        let conn = connection::open_at_path(&db_path).expect("Cannot open database");
        migrations::run(&conn).expect("Cannot run migrations");
        let repo = SqliteProjectRepository::new(Arc::new(Mutex::new(conn)));
        let projects = repo.list_recent(50).unwrap_or_default();

        Self {
            screen: Screen::Home,
            projects,
            save_status: SaveStatus::Idle,
            form_name: String::new(),
            form_level: SpecificationLevel::Basic,
            form_error: None,
            deleting: None,
            repository: repo,
        }
    }
}

impl AppState {
    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::GoToHome => {
                self.screen = Screen::Home;
                self.deleting = None;
                self.reload_projects();
            }
            Message::GoToNewProject => {
                self.screen = Screen::NewProject;
                self.form_name.clear();
                self.form_level = SpecificationLevel::Basic;
                self.form_error = None;
            }
            Message::OpenProject(id) => {
                self.screen = Screen::ProjectDetail(id);
            }
            Message::RequestDeleteProject(id) => {
                self.deleting = Some(id);
            }
            Message::CancelDelete => {
                self.deleting = None;
            }
            Message::ConfirmDeleteProject(id) => {
                if let Err(e) = self.repository.delete(&id) {
                    error!("Error deleting project: {e}");
                }
                self.deleting = None;
                self.reload_projects();
            }
            Message::FormNameChanged(name) => {
                self.form_name = name;
                self.form_error = None;
            }
            Message::FormLevelChanged(level) => {
                self.form_level = level;
            }
            Message::CreateProject => {
                let now = Utc::now();
                match Project::new(
                    ProjectId::new(),
                    &self.form_name,
                    self.form_level.clone(),
                    now,
                ) {
                    Ok(project) => match self.repository.create(&project) {
                        Ok(()) => {
                            self.save_status = SaveStatus::Saved;
                            self.screen = Screen::Home;
                            self.reload_projects();
                        }
                        Err(e) => {
                            self.form_error = Some(format!("Error al guardar: {e}"));
                        }
                    },
                    Err(e) => {
                        self.form_error = Some(e.to_string());
                    }
                }
            }
        }
        Task::none()
    }

    pub fn view(&self) -> Element<'_, Message> {
        let current_project_name: Option<&str> = match &self.screen {
            Screen::ProjectDetail(_) => None,
            _ => None,
        };

        let top = topbar(current_project_name, &self.save_status);
        let side = sidebar(&self.screen);
        let main: Element<'_, Message> = match &self.screen {
            Screen::Home => home_screen(&self.projects, self.deleting.as_ref()),
            Screen::NewProject => project_form_screen(
                &self.form_name,
                &self.form_level,
                self.form_error.as_deref(),
            ),
            Screen::ProjectDetail(_) => home_screen(&self.projects, self.deleting.as_ref()),
        };

        let body = iced::widget::row![side, main].height(iced::Length::Fill);
        iced::widget::column![top, body].into()
    }

    fn reload_projects(&mut self) {
        self.projects = self.repository.list_recent(50).unwrap_or_default();
    }
}

fn resolve_db_path() -> std::path::PathBuf {
    if let Some(dirs) = ProjectDirs::from("com", "SpecForge", "SpecForgeBDD") {
        let data = dirs.data_local_dir().to_path_buf();
        std::fs::create_dir_all(&data).ok();
        data.join("specforge.db")
    } else {
        std::path::PathBuf::from("specforge.db")
    }
}
