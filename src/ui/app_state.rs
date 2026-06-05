use std::sync::{Arc, Mutex};

use chrono::Utc;
use directories::ProjectDirs;
use iced::{Element, Task};
use specforge_bdd::{
    domain::{
        actor::Actor,
        business_rule::BusinessRule,
        enums::{ActorKind, SchemaKind, SpecificationLevel},
        feature::Feature,
        formal_schema::FormalSchema,
        ids::{ActorId, BusinessRuleId, FeatureId, FormalSchemaId, ProjectId},
        project::{Project, ProjectSummary},
    },
    generation::{
        formal_z_generator::{FormalZGenerator, FormalZRuleInput},
        tdd_from_rules_generator::{TddFromRulesGenerator, TddRuleInput},
        utils::normalize_filename,
    },
    infrastructure::{
        ai::assistant::{
            AiAssistant, AmbiguityInput, CoherenceInput, ScenarioSuggestionInput,
            StructureSuggestionInput,
        },
        database::{
            connection, migrations, sqlite_actor_repository::SqliteActorRepository,
            sqlite_business_rule_repository::SqliteBusinessRuleRepository,
            sqlite_feature_repository::SqliteFeatureRepository,
            sqlite_formal_schema_repository::SqliteFormalSchemaRepository,
            sqlite_project_repository::SqliteProjectRepository,
        },
    },
    interview::flow_engine::{FlowEngine, ProjectFlowState},
    ports::{
        actor_repository::ActorRepository, business_rule_repository::BusinessRuleRepository,
        feature_repository::FeatureRepository, formal_schema_repository::FormalSchemaRepository,
        project_repository::ProjectRepository,
    },
};
use tracing::error;

use crate::ui::{
    components::{
        sidebar::sidebar,
        topbar::{SaveStatus, topbar},
    },
    message::{AiProviderType, Message},
    navigation::Screen,
    screens::{
        actors::actors_screen,
        ai_settings::ai_settings_screen,
        features::features_screen,
        formal_spec::{FormalRuleOption, formal_spec_screen},
        home::home_screen,
        project_detail::project_detail_screen,
        project_form::project_form_screen,
        rules::rules_screen,
        scenarios::scenario_review_screen,
        tdd_plan::tdd_plan_screen,
    },
};

pub struct AppState {
    pub screen: Screen,
    pub save_status: SaveStatus,

    // home
    pub projects: Vec<ProjectSummary>,
    pub deleting: Option<ProjectId>,

    // new project form
    pub form_name: String,
    pub form_level: SpecificationLevel,
    pub form_error: Option<String>,

    // open project
    pub current_project: Option<Project>,

    // project info draft
    pub objective_draft: String,

    // actors list + form
    pub actors: Vec<Actor>,
    pub actor_name: String,
    pub actor_kind: ActorKind,
    pub actor_desc: String,
    pub actor_error: Option<String>,

    // features list + form
    pub features: Vec<Feature>,
    pub feature_code: String,
    pub feature_title: String,
    pub feature_error: Option<String>,

    // rules list + form (for current feature)
    pub current_feature: Option<Feature>,
    pub rules: Vec<BusinessRule>,
    pub rule_code: String,
    pub rule_title: String,
    pub rule_desc: String,
    pub rule_error: Option<String>,

    // ui preferences
    pub dark_mode: bool,

    // AI assistant
    pub ai_assistant: AiAssistant,
    pub ai_provider_type: AiProviderType,
    pub ai_api_key_draft: String,
    pub ai_claude_model_draft: String,
    pub ai_ollama_url_draft: String,
    pub ai_ollama_model_draft: String,
    pub ai_minimax_api_key_draft: String,
    pub ai_minimax_model_draft: String,
    pub ai_loading: bool,
    pub ai_suggestion: Option<String>,
    pub ai_suggestion_label: Option<String>,
    pub ai_error: Option<String>,

    // scenario preview & export
    pub feature_preview: Option<String>,
    pub export_result: Option<String>,

    // tdd plan preview & export
    pub tdd_preview: Option<String>,
    pub tdd_export_result: Option<String>,

    // formal Z state
    pub formal_options: Vec<FormalRuleOption>,
    pub formal_schemas: Vec<(BusinessRuleId, String, Vec<FormalSchema>)>,
    pub selected_formal_option: Option<FormalRuleOption>,
    pub schema_code: String,
    pub schema_name: String,
    pub schema_kind: SchemaKind,
    pub schema_state: String,
    pub schema_invariants: String,
    pub schema_preconditions: String,
    pub schema_postconditions: String,
    pub schema_transitions: String,
    pub schema_error: Option<String>,
    pub formal_preview: Option<String>,
    pub formal_export_result: Option<String>,

    // repositories (share a single connection)
    repository: SqliteProjectRepository,
    actor_repo: SqliteActorRepository,
    feature_repo: SqliteFeatureRepository,
    rule_repo: SqliteBusinessRuleRepository,
    schema_repo: SqliteFormalSchemaRepository,
}

impl Default for AppState {
    fn default() -> Self {
        let db_path = resolve_db_path();
        let conn = connection::open_at_path(&db_path).expect("Cannot open database");
        migrations::run(&conn).expect("Cannot run migrations");
        let conn = Arc::new(Mutex::new(conn));

        let repository = SqliteProjectRepository::new(conn.clone());
        let actor_repo = SqliteActorRepository::new(conn.clone());
        let feature_repo = SqliteFeatureRepository::new(conn.clone());
        let rule_repo = SqliteBusinessRuleRepository::new(conn.clone());
        let schema_repo = SqliteFormalSchemaRepository::new(conn.clone());
        let projects = repository.list_recent(50).unwrap_or_default();

        Self {
            screen: Screen::Home,
            save_status: SaveStatus::Idle,
            projects,
            deleting: None,
            form_name: String::new(),
            form_level: SpecificationLevel::Basic,
            form_error: None,
            current_project: None,
            objective_draft: String::new(),
            actors: Vec::new(),
            actor_name: String::new(),
            actor_kind: ActorKind::Person,
            actor_desc: String::new(),
            actor_error: None,
            features: Vec::new(),
            feature_code: String::new(),
            feature_title: String::new(),
            feature_error: None,
            current_feature: None,
            rules: Vec::new(),
            rule_code: String::new(),
            rule_title: String::new(),
            rule_desc: String::new(),
            rule_error: None,
            dark_mode: false,
            ai_assistant: {
                let key = std::env::var("ANTHROPIC_API_KEY").unwrap_or_default();
                if key.is_empty() {
                    AiAssistant::NotConfigured
                } else {
                    AiAssistant::claude(key, "claude-haiku-4-5-20251001")
                }
            },
            ai_provider_type: {
                if std::env::var("ANTHROPIC_API_KEY").is_ok_and(|k| !k.is_empty()) {
                    AiProviderType::Claude
                } else {
                    AiProviderType::None
                }
            },
            ai_api_key_draft: String::new(),
            ai_claude_model_draft: "claude-haiku-4-5-20251001".to_owned(),
            ai_ollama_url_draft: "http://localhost:11434".to_owned(),
            ai_ollama_model_draft: "llama3.2".to_owned(),
            ai_minimax_api_key_draft: String::new(),
            ai_minimax_model_draft: "MiniMax-M3".to_owned(),
            ai_loading: false,
            ai_suggestion: None,
            ai_suggestion_label: None,
            ai_error: None,
            feature_preview: None,
            export_result: None,
            tdd_preview: None,
            tdd_export_result: None,
            formal_options: Vec::new(),
            formal_schemas: Vec::new(),
            selected_formal_option: None,
            schema_code: String::new(),
            schema_name: String::new(),
            schema_kind: SchemaKind::State,
            schema_state: String::new(),
            schema_invariants: String::new(),
            schema_preconditions: String::new(),
            schema_postconditions: String::new(),
            schema_transitions: String::new(),
            schema_error: None,
            formal_preview: None,
            formal_export_result: None,
            repository,
            actor_repo,
            feature_repo,
            rule_repo,
            schema_repo,
        }
    }
}

impl AppState {
    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            // ── ui ────────────────────────────────────────────────────────
            Message::ToggleTheme => {
                self.dark_mode = !self.dark_mode;
            }

            // ── navigation ────────────────────────────────────────────────
            Message::GoToHome => {
                self.screen = Screen::Home;
                self.deleting = None;
                self.current_project = None;
                self.reload_projects();
            }
            Message::GoToNewProject => {
                self.screen = Screen::NewProject;
                self.form_name.clear();
                self.form_level = SpecificationLevel::Basic;
                self.form_error = None;
            }
            Message::OpenProject(id) | Message::GoToProjectInfo(id) => {
                self.load_project_info(id);
            }
            Message::GoToActors(id) => {
                self.actors = self.actor_repo.list_by_project(&id).unwrap_or_default();
                self.actor_name.clear();
                self.actor_kind = ActorKind::Person;
                self.actor_desc.clear();
                self.actor_error = None;
                self.screen = Screen::Actors(id);
            }
            Message::GoToFeatures(id) => {
                self.features = self.feature_repo.list_by_project(&id).unwrap_or_default();
                self.feature_code.clear();
                self.feature_title.clear();
                self.feature_error = None;
                self.screen = Screen::Features(id);
            }
            Message::GoToRules(project_id, feature_id) => {
                if self.current_feature.as_ref().map(|f| f.id()) != Some(&feature_id) {
                    if self.features.is_empty() {
                        self.features = self
                            .feature_repo
                            .list_by_project(&project_id)
                            .unwrap_or_default();
                    }
                    self.current_feature = self
                        .features
                        .iter()
                        .find(|f| f.id() == &feature_id)
                        .cloned();
                }
                self.rules = self
                    .rule_repo
                    .list_by_feature(&feature_id)
                    .unwrap_or_default();
                self.rule_code.clear();
                self.rule_title.clear();
                self.rule_desc.clear();
                self.rule_error = None;
                self.screen = Screen::Rules(project_id, feature_id);
            }
            Message::GoToScenarioReview(id) => {
                self.feature_preview = None;
                self.export_result = None;
                self.screen = Screen::ScenarioReview(id);
            }

            // ── delete project ────────────────────────────────────────────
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

            // ── new project form ──────────────────────────────────────────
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

            // ── project info ──────────────────────────────────────────────
            Message::ProjectObjectiveChanged(s) => {
                self.objective_draft = s;
            }
            Message::SaveProjectObjective(id) => {
                if let Some(project) = &mut self.current_project
                    && project.id() == &id
                {
                    project.update_objective(&self.objective_draft, Utc::now());
                    if let Err(e) = self.repository.update(project) {
                        error!("Error saving objective: {e}");
                    } else {
                        self.save_status = SaveStatus::Saved;
                    }
                }
            }

            // ── actors ────────────────────────────────────────────────────
            Message::ActorNameChanged(s) => {
                self.actor_name = s;
                self.actor_error = None;
            }
            Message::ActorKindChanged(k) => {
                self.actor_kind = k;
            }
            Message::ActorDescChanged(s) => {
                self.actor_desc = s;
            }
            Message::CreateActor(project_id) => {
                let now = Utc::now();
                match Actor::new(
                    ActorId::new(),
                    project_id.clone(),
                    &self.actor_name,
                    self.actor_kind.clone(),
                    now,
                ) {
                    Ok(actor) => match self.actor_repo.create(&actor) {
                        Ok(()) => {
                            self.actors = self
                                .actor_repo
                                .list_by_project(&project_id)
                                .unwrap_or_default();
                            self.actor_name.clear();
                            self.actor_desc.clear();
                            self.actor_kind = ActorKind::Person;
                            self.save_status = SaveStatus::Saved;
                        }
                        Err(e) => {
                            self.actor_error = Some(format!("Error al guardar: {e}"));
                        }
                    },
                    Err(e) => {
                        self.actor_error = Some(e.to_string());
                    }
                }
            }
            Message::DeleteActor(actor_id, project_id) => {
                if let Err(e) = self.actor_repo.delete(&actor_id) {
                    error!("Error deleting actor: {e}");
                }
                self.actors = self
                    .actor_repo
                    .list_by_project(&project_id)
                    .unwrap_or_default();
            }

            // ── features ──────────────────────────────────────────────────
            Message::FeatureCodeChanged(s) => {
                self.feature_code = s;
                self.feature_error = None;
            }
            Message::FeatureTitleChanged(s) => {
                self.feature_title = s;
                self.feature_error = None;
            }
            Message::CreateFeature(project_id) => {
                let now = Utc::now();
                match Feature::new(
                    FeatureId::new(),
                    project_id.clone(),
                    &self.feature_code,
                    &self.feature_title,
                    now,
                ) {
                    Ok(feature) => match self.feature_repo.create(&feature) {
                        Ok(()) => {
                            self.features = self
                                .feature_repo
                                .list_by_project(&project_id)
                                .unwrap_or_default();
                            self.feature_code.clear();
                            self.feature_title.clear();
                            self.save_status = SaveStatus::Saved;
                        }
                        Err(e) => {
                            self.feature_error = Some(format!("Error al guardar: {e}"));
                        }
                    },
                    Err(e) => {
                        self.feature_error = Some(e.to_string());
                    }
                }
            }
            Message::DeleteFeature(feature_id, project_id) => {
                if let Err(e) = self.feature_repo.delete(&feature_id) {
                    error!("Error deleting feature: {e}");
                }
                self.features = self
                    .feature_repo
                    .list_by_project(&project_id)
                    .unwrap_or_default();
            }

            // ── rules ─────────────────────────────────────────────────────
            Message::RuleCodeChanged(s) => {
                self.rule_code = s;
                self.rule_error = None;
            }
            Message::RuleTitleChanged(s) => {
                self.rule_title = s;
                self.rule_error = None;
            }
            Message::RuleDescChanged(s) => {
                self.rule_desc = s;
                self.rule_error = None;
            }
            Message::CreateRule(feature_id, _project_id) => {
                let now = Utc::now();
                match BusinessRule::new(
                    BusinessRuleId::new(),
                    feature_id.clone(),
                    &self.rule_code,
                    &self.rule_title,
                    &self.rule_desc,
                    now,
                ) {
                    Ok(rule) => match self.rule_repo.create(&rule) {
                        Ok(()) => {
                            self.rules = self
                                .rule_repo
                                .list_by_feature(&feature_id)
                                .unwrap_or_default();
                            self.rule_code.clear();
                            self.rule_title.clear();
                            self.rule_desc.clear();
                            self.save_status = SaveStatus::Saved;
                        }
                        Err(e) => {
                            self.rule_error = Some(format!("Error al guardar: {e}"));
                        }
                    },
                    Err(e) => {
                        self.rule_error = Some(e.to_string());
                    }
                }
            }
            Message::DeleteRule(rule_id, feature_id, _project_id) => {
                if let Err(e) = self.rule_repo.delete(&rule_id) {
                    error!("Error deleting rule: {e}");
                }
                self.rules = self
                    .rule_repo
                    .list_by_feature(&feature_id)
                    .unwrap_or_default();
            }
            Message::ToggleRuleFormal(rule_id, feature_id, _project_id) => {
                let current = self
                    .rules
                    .iter()
                    .find(|r| r.id() == &rule_id)
                    .map(|r| r.is_formal_required())
                    .unwrap_or(false);
                if let Err(e) = self.rule_repo.set_formal(&rule_id, !current) {
                    error!("Error toggling formal: {e}");
                }
                self.rules = self
                    .rule_repo
                    .list_by_feature(&feature_id)
                    .unwrap_or_default();
            }

            // ── scenarios ─────────────────────────────────────────────────
            Message::GenerateFeatureFile(project_id) => {
                self.feature_preview = Some(self.build_gherkin_preview(&project_id));
            }
            Message::ExportFeatureFile => {
                if let Some(preview) = &self.feature_preview {
                    let name = self
                        .current_project
                        .as_ref()
                        .map(|p| normalize_filename(p.name()))
                        .unwrap_or_else(|| "proyecto".to_owned());
                    let path = resolve_export_path(&format!("{name}.feature"));
                    match std::fs::write(&path, preview) {
                        Ok(()) => {
                            self.export_result = Some(format!("Exportado en {}", path.display()));
                        }
                        Err(e) => {
                            self.export_result = Some(format!("Error al exportar: {e}"));
                        }
                    }
                }
            }

            // ── tdd plan ──────────────────────────────────────────────────
            Message::GoToTddPlan(id) => {
                self.tdd_preview = None;
                self.tdd_export_result = None;
                self.screen = Screen::TddPlan(id);
            }
            Message::GenerateTddPlan(project_id) => {
                self.tdd_preview = Some(self.build_tdd_preview(&project_id));
            }
            Message::ExportTddPlan => {
                if let Some(preview) = &self.tdd_preview {
                    let name = self
                        .current_project
                        .as_ref()
                        .map(|p| normalize_filename(p.name()))
                        .unwrap_or_else(|| "proyecto".to_owned());
                    let path = resolve_export_path(&format!("{name}_PLAN_TDD.md"));
                    match std::fs::write(&path, preview) {
                        Ok(()) => {
                            self.tdd_export_result =
                                Some(format!("Exportado en {}", path.display()));
                        }
                        Err(e) => {
                            self.tdd_export_result = Some(format!("Error al exportar: {e}"));
                        }
                    }
                }
            }

            // ── formal Z ──────────────────────────────────────────────────
            Message::GoToFormalSpec(id) => {
                self.load_formal_data(&id);
                self.reset_schema_form();
                self.formal_preview = None;
                self.formal_export_result = None;
                self.screen = Screen::FormalSpec(id);
            }
            Message::SelectFormalRule(opt) => {
                self.selected_formal_option = Some(opt);
                self.schema_error = None;
            }
            Message::SchemaCodeChanged(s) => {
                self.schema_code = s;
                self.schema_error = None;
            }
            Message::SchemaNameChanged(s) => {
                self.schema_name = s;
                self.schema_error = None;
            }
            Message::SchemaKindChanged(k) => {
                self.schema_kind = k;
            }
            Message::SchemaStateChanged(s) => {
                self.schema_state = s;
            }
            Message::SchemaInvariantsChanged(s) => {
                self.schema_invariants = s;
            }
            Message::SchemaPreconditionsChanged(s) => {
                self.schema_preconditions = s;
            }
            Message::SchemaPostconditionsChanged(s) => {
                self.schema_postconditions = s;
            }
            Message::SchemaTransitionsChanged(s) => {
                self.schema_transitions = s;
            }
            Message::CreateFormalSchema => {
                if let Some(opt) = self.selected_formal_option.clone() {
                    let now = Utc::now();
                    match FormalSchema::new(
                        FormalSchemaId::new(),
                        opt.id.clone(),
                        &self.schema_code,
                        &self.schema_name,
                        self.schema_kind.clone(),
                        now,
                    ) {
                        Ok(mut schema) => {
                            schema.set_state_definition(&self.schema_state, now);
                            schema.set_invariants(&self.schema_invariants, now);
                            schema.set_preconditions(&self.schema_preconditions, now);
                            schema.set_postconditions(&self.schema_postconditions, now);
                            schema.set_transitions(&self.schema_transitions, now);
                            match self.schema_repo.create(&schema) {
                                Ok(()) => {
                                    self.reset_schema_form();
                                    self.save_status = SaveStatus::Saved;
                                    if let Screen::FormalSpec(pid) = self.screen.clone() {
                                        self.load_formal_data(&pid);
                                    }
                                }
                                Err(e) => {
                                    self.schema_error = Some(format!("Error al guardar: {e}"));
                                }
                            }
                        }
                        Err(e) => {
                            self.schema_error = Some(e.to_string());
                        }
                    }
                } else {
                    self.schema_error = Some("Selecciona una regla formal primero.".to_owned());
                }
            }
            Message::DeleteFormalSchema(schema_id, rule_id, project_id) => {
                if let Err(e) = self.schema_repo.delete(&schema_id) {
                    error!("Error deleting schema: {e}");
                }
                self.load_formal_data(&project_id);
                let _ = rule_id;
            }
            Message::GenerateFormalZ(project_id) => {
                self.formal_preview = Some(self.build_formal_z_preview(&project_id));
            }
            Message::ExportFormalZ => {
                if let Some(preview) = &self.formal_preview {
                    let name = self
                        .current_project
                        .as_ref()
                        .map(|p| normalize_filename(p.name()))
                        .unwrap_or_else(|| "proyecto".to_owned());
                    let path = resolve_export_path(&format!("{name}_ESPECIFICACION_FORMAL_Z.md"));
                    match std::fs::write(&path, preview) {
                        Ok(()) => {
                            self.formal_export_result =
                                Some(format!("Exportado en {}", path.display()));
                        }
                        Err(e) => {
                            self.formal_export_result = Some(format!("Error al exportar: {e}"));
                        }
                    }
                }
            }

            // ── AI settings ───────────────────────────────────────────────
            Message::GoToAiSettings => {
                self.screen = Screen::AiSettings;
            }
            Message::AiSelectProvider(p) => {
                self.ai_provider_type = p;
            }
            Message::AiApiKeyChanged(s) => {
                self.ai_api_key_draft = s;
            }
            Message::AiClaudeModelChanged(s) => {
                self.ai_claude_model_draft = s;
            }
            Message::AiOllamaUrlChanged(s) => {
                self.ai_ollama_url_draft = s;
            }
            Message::AiOllamaModelChanged(s) => {
                self.ai_ollama_model_draft = s;
            }
            Message::AiMinimaxApiKeyChanged(s) => {
                self.ai_minimax_api_key_draft = s;
            }
            Message::AiMinimaxModelChanged(s) => {
                self.ai_minimax_model_draft = s;
            }
            Message::AiSaveConfig => {
                self.ai_assistant = match &self.ai_provider_type {
                    AiProviderType::Claude => AiAssistant::claude(
                        self.ai_api_key_draft.clone(),
                        self.ai_claude_model_draft.clone(),
                    ),
                    AiProviderType::MiniMax => AiAssistant::minimax(
                        self.ai_minimax_api_key_draft.clone(),
                        self.ai_minimax_model_draft.clone(),
                    ),
                    AiProviderType::Ollama => AiAssistant::ollama(
                        self.ai_ollama_model_draft.clone(),
                        self.ai_ollama_url_draft.clone(),
                    ),
                    AiProviderType::None => AiAssistant::NotConfigured,
                };
                self.ai_error = None;
            }

            // ── AI responses ──────────────────────────────────────────────
            Message::AiSuggestionReady(text) => {
                self.ai_loading = false;
                self.ai_suggestion = Some(text);
                self.ai_error = None;
            }
            Message::AiError(msg) => {
                self.ai_loading = false;
                self.ai_error = Some(msg);
                self.ai_suggestion = None;
            }
            Message::AiClearSuggestion => {
                self.ai_loading = false;
                self.ai_suggestion = None;
                self.ai_suggestion_label = None;
                self.ai_error = None;
            }

            // ── AI requests ───────────────────────────────────────────────
            Message::AiSuggestScenarios(project_id) => {
                let input = self.build_scenario_ai_input(&project_id);
                let assistant = self.ai_assistant.clone();
                self.ai_loading = true;
                self.ai_suggestion = None;
                self.ai_suggestion_label = Some("Sugerencias de escenarios Gherkin".to_owned());
                self.ai_error = None;
                return Task::future(async move {
                    match assistant.suggest_scenarios(input).await {
                        Ok(t) => Message::AiSuggestionReady(t),
                        Err(e) => Message::AiError(e),
                    }
                });
            }
            Message::AiDetectAmbiguity(project_id, feature_id) => {
                let input = self.build_ambiguity_ai_input(&feature_id);
                let assistant = self.ai_assistant.clone();
                self.ai_loading = true;
                self.ai_suggestion = None;
                self.ai_suggestion_label = Some("Análisis de ambigüedad en reglas".to_owned());
                self.ai_error = None;
                let _ = project_id;
                return Task::future(async move {
                    match assistant.detect_ambiguity(input).await {
                        Ok(t) => Message::AiSuggestionReady(t),
                        Err(e) => Message::AiError(e),
                    }
                });
            }
            Message::AiSuggestStructure(project_id) => {
                let input = self.build_structure_ai_input(&project_id);
                let assistant = self.ai_assistant.clone();
                self.ai_loading = true;
                self.ai_suggestion = None;
                self.ai_suggestion_label =
                    Some("Sugerencias de estructura del proyecto".to_owned());
                self.ai_error = None;
                return Task::future(async move {
                    match assistant.suggest_structure(input).await {
                        Ok(t) => Message::AiSuggestionReady(t),
                        Err(e) => Message::AiError(e),
                    }
                });
            }
            Message::AiReviewCoherence(project_id) => {
                let input = self.build_coherence_ai_input(&project_id);
                let assistant = self.ai_assistant.clone();
                self.ai_loading = true;
                self.ai_suggestion = None;
                self.ai_suggestion_label = Some("Revisión de coherencia del proyecto".to_owned());
                self.ai_error = None;
                return Task::future(async move {
                    match assistant.review_coherence(input).await {
                        Ok(t) => Message::AiSuggestionReady(t),
                        Err(e) => Message::AiError(e),
                    }
                });
            }
        }
        Task::none()
    }

    pub fn view(&self) -> Element<'_, Message> {
        let project_name = self.current_project.as_ref().map(|p| p.name());
        let project_id = screen_project_id(&self.screen);
        let progress = if project_id.is_some() {
            Some(FlowEngine::progress(&self.current_flow_state()).overall_percent)
        } else {
            None
        };
        let top = topbar(project_name, &self.save_status, progress, self.dark_mode);
        let side = sidebar(&self.screen, project_id);

        let main: Element<'_, Message> = match &self.screen {
            Screen::Home => home_screen(&self.projects, self.deleting.as_ref()),
            Screen::NewProject => project_form_screen(
                &self.form_name,
                &self.form_level,
                self.form_error.as_deref(),
            ),
            Screen::ProjectInfo(_) => {
                let flow_state = self.current_flow_state();
                let prog = FlowEngine::progress(&flow_state);
                if let Some(project) = &self.current_project {
                    project_detail_screen(
                        project,
                        &self.objective_draft,
                        prog.next_action,
                        prog.overall_percent,
                    )
                } else {
                    home_screen(&self.projects, self.deleting.as_ref())
                }
            }
            Screen::Actors(project_id) => actors_screen(
                project_id,
                &self.actors,
                &self.actor_name,
                &self.actor_kind,
                &self.actor_desc,
                self.actor_error.as_deref(),
            ),
            Screen::Features(project_id) => features_screen(
                project_id,
                &self.features,
                &self.feature_code,
                &self.feature_title,
                self.feature_error.as_deref(),
            ),
            Screen::Rules(project_id, feature_id) => rules_screen(
                project_id,
                feature_id,
                self.current_feature.as_ref(),
                &self.rules,
                &self.rule_code,
                &self.rule_title,
                &self.rule_desc,
                self.rule_error.as_deref(),
            ),
            Screen::ScenarioReview(project_id) => {
                let flow_state = self.current_flow_state();
                let next_action = FlowEngine::progress(&flow_state).next_action;
                scenario_review_screen(
                    project_id,
                    self.feature_preview.as_deref(),
                    self.export_result.as_deref(),
                    next_action,
                )
            }
            Screen::TddPlan(project_id) => tdd_plan_screen(
                project_id,
                self.tdd_preview.as_deref(),
                self.tdd_export_result.as_deref(),
            ),
            Screen::FormalSpec(project_id) => formal_spec_screen(
                project_id,
                &self.formal_options,
                self.selected_formal_option.as_ref(),
                &self.formal_schemas,
                &self.schema_code,
                &self.schema_name,
                &self.schema_kind,
                &self.schema_state,
                &self.schema_invariants,
                &self.schema_preconditions,
                &self.schema_postconditions,
                &self.schema_transitions,
                self.schema_error.as_deref(),
                self.formal_preview.as_deref(),
                self.formal_export_result.as_deref(),
            ),
            Screen::AiSettings => ai_settings_screen(
                &self.ai_provider_type,
                &self.ai_api_key_draft,
                &self.ai_claude_model_draft,
                &self.ai_ollama_url_draft,
                &self.ai_ollama_model_draft,
                &self.ai_minimax_api_key_draft,
                &self.ai_minimax_model_draft,
                self.ai_assistant.is_configured(),
                self.ai_error.as_deref(),
            ),
        };

        let ai = build_ai_panel(
            self.ai_loading,
            self.ai_suggestion_label.as_deref(),
            self.ai_suggestion.as_deref(),
            self.ai_error.as_deref(),
        );

        let body = iced::widget::row![side, main].height(iced::Length::Fill);
        iced::widget::column![top, body, ai].into()
    }

    // ── private helpers ───────────────────────────────────────────────────────

    fn load_project_info(&mut self, id: ProjectId) {
        match self.repository.find_by_id(&id) {
            Ok(Some(project)) => {
                self.objective_draft = project.objective().to_owned();
                self.current_project = Some(project);
                self.screen = Screen::ProjectInfo(id);
            }
            Ok(None) => {
                error!("Project not found: {id}");
            }
            Err(e) => {
                error!("Error loading project: {e}");
            }
        }
    }

    fn reload_projects(&mut self) {
        self.projects = self.repository.list_recent(50).unwrap_or_default();
    }

    fn current_flow_state(&self) -> ProjectFlowState {
        ProjectFlowState {
            has_name: self
                .current_project
                .as_ref()
                .map(|p| !p.name().is_empty())
                .unwrap_or(false),
            has_objective: self
                .current_project
                .as_ref()
                .map(|p| !p.objective().is_empty())
                .unwrap_or(false),
            actor_count: self.actors.len(),
            feature_count: self.features.len(),
            rule_count: self.rules.len(),
            scenario_count: if self.feature_preview.is_some() { 1 } else { 0 },
        }
    }

    fn build_tdd_preview(&self, project_id: &ProjectId) -> String {
        let features = self
            .feature_repo
            .list_by_project(project_id)
            .unwrap_or_default();
        let pairs: Vec<(Feature, Vec<BusinessRule>)> = features
            .into_iter()
            .map(|feature| {
                let rules = self
                    .rule_repo
                    .list_by_feature(feature.id())
                    .unwrap_or_default();
                (feature, rules)
            })
            .collect();
        let inputs: Vec<TddRuleInput<'_>> = pairs
            .iter()
            .map(|(feature, rules)| TddRuleInput { feature, rules })
            .collect();

        let (name, version) = self
            .current_project
            .as_ref()
            .map(|p| (p.name().to_owned(), p.version()))
            .unwrap_or_else(|| ("Proyecto".to_owned(), 1));

        TddFromRulesGenerator::generate(&name, version, Utc::now(), &inputs)
    }

    fn build_gherkin_preview(&self, project_id: &ProjectId) -> String {
        let features = self
            .feature_repo
            .list_by_project(project_id)
            .unwrap_or_default();
        if features.is_empty() {
            return "# No hay funcionalidades registradas.\n# Agrega funcionalidades y reglas primero.\n"
                .to_owned();
        }

        let mut out = String::new();
        for feature in &features {
            let rules = self
                .rule_repo
                .list_by_feature(feature.id())
                .unwrap_or_default();
            out.push_str("# language: es\n\n");
            out.push_str(&format!("Característica: {}\n", feature.title()));
            if rules.is_empty() {
                out.push_str("  # Sin reglas registradas para esta funcionalidad.\n");
            }
            for rule in &rules {
                out.push('\n');
                out.push_str(&format!("  Regla: {}\n", rule.title()));
                out.push('\n');
                out.push_str(&format!("    Escenario: Verificar que {}\n", rule.title()));
                out.push_str("      Dado que el sistema está en estado inicial\n");
                out.push_str("      Cuando se evalúa la condición de la regla\n");
                out.push_str(&format!("      Entonces {}\n", rule.description()));
            }
            out.push('\n');
        }
        out
    }

    fn load_formal_data(&mut self, project_id: &ProjectId) {
        let features = self
            .feature_repo
            .list_by_project(project_id)
            .unwrap_or_default();
        let mut options: Vec<FormalRuleOption> = Vec::new();
        let mut schemas_map: Vec<(BusinessRuleId, String, Vec<FormalSchema>)> = Vec::new();

        for feature in &features {
            let rules = self
                .rule_repo
                .list_by_feature(feature.id())
                .unwrap_or_default();
            for rule in rules {
                if rule.is_formal_required() {
                    let label = format!("{}: {}", rule.code(), rule.title());
                    options.push(FormalRuleOption {
                        id: rule.id().clone(),
                        label: label.clone(),
                    });
                    let rule_schemas = self.schema_repo.list_by_rule(rule.id()).unwrap_or_default();
                    schemas_map.push((rule.id().clone(), label, rule_schemas));
                }
            }
        }

        self.formal_options = options;
        self.formal_schemas = schemas_map;
    }

    fn reset_schema_form(&mut self) {
        self.selected_formal_option = None;
        self.schema_code.clear();
        self.schema_name.clear();
        self.schema_kind = SchemaKind::State;
        self.schema_state.clear();
        self.schema_invariants.clear();
        self.schema_preconditions.clear();
        self.schema_postconditions.clear();
        self.schema_transitions.clear();
        self.schema_error = None;
    }

    fn build_formal_z_preview(&self, project_id: &ProjectId) -> String {
        let features = self
            .feature_repo
            .list_by_project(project_id)
            .unwrap_or_default();
        let mut inputs_data: Vec<(String, String, String, String, Vec<FormalSchema>)> = Vec::new();

        for feature in &features {
            let rules = self
                .rule_repo
                .list_by_feature(feature.id())
                .unwrap_or_default();
            for rule in &rules {
                if rule.is_formal_required() {
                    let schemas = self.schema_repo.list_by_rule(rule.id()).unwrap_or_default();
                    inputs_data.push((
                        feature.code().to_owned(),
                        feature.title().to_owned(),
                        rule.code().to_owned(),
                        rule.title().to_owned(),
                        schemas,
                    ));
                }
            }
        }

        let inputs: Vec<FormalZRuleInput<'_>> = inputs_data
            .iter()
            .map(|(fc, ft, rc, rt, schemas)| FormalZRuleInput {
                feature_code: fc,
                feature_title: ft,
                rule_code: rc,
                rule_title: rt,
                schemas,
            })
            .collect();

        let (name, version) = self
            .current_project
            .as_ref()
            .map(|p| (p.name().to_owned(), p.version()))
            .unwrap_or_else(|| ("Proyecto".to_owned(), 1));

        FormalZGenerator::generate(&name, version, Utc::now(), &inputs)
    }

    // ── AI input builders ─────────────────────────────────────────────────────

    fn build_scenario_ai_input(&self, project_id: &ProjectId) -> ScenarioSuggestionInput {
        let features = self
            .feature_repo
            .list_by_project(project_id)
            .unwrap_or_default();
        let mut lines = String::new();
        for f in &features {
            let rules = self.rule_repo.list_by_feature(f.id()).unwrap_or_default();
            for r in &rules {
                lines.push_str(&format!(
                    "- {}: {} — {}\n",
                    r.code(),
                    r.title(),
                    r.description()
                ));
            }
        }
        ScenarioSuggestionInput {
            feature_title: self
                .current_project
                .as_ref()
                .map(|p| p.name().to_owned())
                .unwrap_or_default(),
            rule_code: "múltiples".to_owned(),
            rule_title: "ver lista".to_owned(),
            rule_description: lines,
        }
    }

    fn build_ambiguity_ai_input(&self, feature_id: &FeatureId) -> AmbiguityInput {
        let rules = self
            .rule_repo
            .list_by_feature(feature_id)
            .unwrap_or_default();
        let text = rules
            .iter()
            .map(|r| format!("{}: {} — {}", r.code(), r.title(), r.description()))
            .collect::<Vec<_>>()
            .join("\n");
        let feature_name = self
            .current_feature
            .as_ref()
            .map(|f| f.title().to_owned())
            .unwrap_or_default();
        AmbiguityInput {
            text,
            context: feature_name,
        }
    }

    fn build_structure_ai_input(&self, project_id: &ProjectId) -> StructureSuggestionInput {
        let actors = self
            .actor_repo
            .list_by_project(project_id)
            .unwrap_or_default()
            .into_iter()
            .map(|a| a.name().to_owned())
            .collect();
        let features = self
            .feature_repo
            .list_by_project(project_id)
            .unwrap_or_default()
            .into_iter()
            .map(|f| format!("{}: {}", f.code(), f.title()))
            .collect();
        let (name, objective) = self
            .current_project
            .as_ref()
            .map(|p| (p.name().to_owned(), p.objective().to_owned()))
            .unwrap_or_default();
        StructureSuggestionInput {
            project_name: name,
            objective,
            actors,
            features,
        }
    }

    fn build_coherence_ai_input(&self, project_id: &ProjectId) -> CoherenceInput {
        let features = self
            .feature_repo
            .list_by_project(project_id)
            .unwrap_or_default();
        let mut lines: Vec<String> = Vec::new();
        for f in &features {
            lines.push(format!("Funcionalidad {}: {}", f.code(), f.title()));
            let rules = self.rule_repo.list_by_feature(f.id()).unwrap_or_default();
            for r in &rules {
                lines.push(format!(
                    "  Regla {}: {} — {}",
                    r.code(),
                    r.title(),
                    r.description()
                ));
            }
        }
        let name = self
            .current_project
            .as_ref()
            .map(|p| p.name().to_owned())
            .unwrap_or_default();
        CoherenceInput {
            project_name: name,
            features_and_rules: lines,
        }
    }
}

fn build_ai_panel<'a>(
    loading: bool,
    label: Option<&'a str>,
    suggestion: Option<&'a str>,
    error: Option<&'a str>,
) -> iced::Element<'a, Message> {
    use crate::ui::theme::{ERROR_COLOR, HINT_COLOR, MUTED_COLOR};
    use iced::{
        Background, Border, Length,
        widget::{button, column, container, row, scrollable, text},
    };

    if !loading && suggestion.is_none() && error.is_none() {
        return text("").size(1).into();
    }

    let content: iced::Element<'a, Message> = if loading {
        text(format!(
            "⟳ Consultando IA{}",
            label.map(|l| format!(" — {l}")).unwrap_or_default()
        ))
        .size(13)
        .color(HINT_COLOR)
        .into()
    } else if let Some(err) = error {
        row![
            text(format!("✗ {err}"))
                .size(13)
                .color(ERROR_COLOR)
                .width(Length::Fill),
            button(text("✕").size(11))
                .on_press(Message::AiClearSuggestion)
                .padding([2, 6]),
        ]
        .spacing(8)
        .align_y(iced::Alignment::Center)
        .into()
    } else if let Some(sug) = suggestion {
        let header = row![
            text(label.unwrap_or("✨ Sugerencia IA"))
                .size(13)
                .color(HINT_COLOR)
                .width(Length::Fill),
            button(text("✕").size(11))
                .on_press(Message::AiClearSuggestion)
                .padding([2, 6]),
        ]
        .spacing(8)
        .align_y(iced::Alignment::Center);
        column![
            header,
            scrollable(
                text(sug)
                    .size(12)
                    .font(iced::Font::MONOSPACE)
                    .color(MUTED_COLOR)
            )
            .height(Length::Fixed(160.0)),
        ]
        .spacing(6)
        .into()
    } else {
        text("").size(1).into()
    };

    container(content)
        .width(Length::Fill)
        .padding([8, 16])
        .style(|_| iced::widget::container::Style {
            background: Some(Background::Color(iced::Color::from_rgb(0.97, 0.98, 1.0))),
            border: Border {
                width: 1.0,
                color: iced::Color::from_rgb(0.80, 0.85, 0.95),
                radius: 0.0.into(),
            },
            ..Default::default()
        })
        .into()
}

fn screen_project_id(screen: &Screen) -> Option<&ProjectId> {
    match screen {
        Screen::ProjectInfo(id)
        | Screen::Actors(id)
        | Screen::Features(id)
        | Screen::ScenarioReview(id)
        | Screen::TddPlan(id)
        | Screen::FormalSpec(id) => Some(id),
        Screen::Rules(id, _) => Some(id),
        Screen::Home | Screen::NewProject | Screen::AiSettings => None,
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

fn resolve_export_path(filename: &str) -> std::path::PathBuf {
    if let Some(dirs) = ProjectDirs::from("com", "SpecForge", "SpecForgeBDD") {
        let export_dir = dirs.data_local_dir().join("exports");
        std::fs::create_dir_all(&export_dir).ok();
        export_dir.join(filename)
    } else {
        std::path::PathBuf::from(filename)
    }
}
