use std::sync::{Arc, Mutex};

use chrono::Utc;
use directories::ProjectDirs;
use iced::{Element, Task};
use iced::widget::text_editor;
use specforge_bdd::{
    domain::{
        actor::Actor,
        business_rule::BusinessRule,
        enums::{
            ActorKind, NfCategory, RiskLevel, SchemaKind, SpecificationLevel, TaskPriority,
            TaskStatus, TeamRole,
        },
        feature::Feature,
        formal_schema::FormalSchema,
        ids::{
            ActorId, BusinessRuleId, FeatureId, FormalSchemaId, NfRequirementId, ProjectId,
            RiskItemId, TaskId, TeamMemberId,
        },
        nf_requirement::NfRequirement,
        project::{Project, ProjectSummary},
        risk_item::RiskItem,
        task::Task as DomainTask,
        team_member::TeamMember,
    },
    generation::{
        design_pattern_suggester,
        formal_z_generator::{FormalZGenerator, FormalZRuleInput},
        solid_review_generator::{self, SolidReviewInput},
        task_list_generator::seed_tasks,
        tdd_from_rules_generator::{TddFromRulesGenerator, TddRuleInput},
        utils::normalize_filename,
    },
    infrastructure::{
        ai::assistant::{
            AiAssistant, AmbiguityInput, CoherenceInput, FeatureDescriptionSuggestionInput,
            FeatureTitleSuggestionInput, RuleImprovementInput, ScenarioSuggestionInput,
            StructureSuggestionInput,
        },
        database::{
            connection, migrations, sqlite_actor_repository::SqliteActorRepository,
            sqlite_business_rule_repository::SqliteBusinessRuleRepository,
            sqlite_feature_repository::SqliteFeatureRepository,
            sqlite_formal_schema_repository::SqliteFormalSchemaRepository,
            sqlite_nf_requirement_repository::SqliteNfRequirementRepository,
            sqlite_project_repository::SqliteProjectRepository,
            sqlite_risk_item_repository::SqliteRiskItemRepository,
            sqlite_task_repository::SqliteTaskRepository,
            sqlite_team_member_repository::SqliteTeamMemberRepository,
        },
    },
    interview::flow_engine::{FlowEngine, ProjectFlowState},
    ports::{
        actor_repository::ActorRepository, business_rule_repository::BusinessRuleRepository,
        feature_repository::FeatureRepository, formal_schema_repository::FormalSchemaRepository,
        nf_requirement_repository::NfRequirementRepository, project_repository::ProjectRepository,
        risk_item_repository::RiskItemRepository, task_repository::TaskRepository,
        team_member_repository::TeamMemberRepository,
    },
};
use tracing::error;

use crate::ui::{
    components::{
        sidebar::sidebar,
        topbar::{SaveStatus, topbar},
    },
    message::{AiProviderType, Message, StageFilter, StatusFilter},
    navigation::Screen,
    screens::{
        actors::actors_screen,
        ai_settings::ai_settings_screen,
        analysis::analysis_screen,
        audit::audit_screen,
        deployment::deployment_screen,
        design_patterns::design_patterns_screen,
        features::features_screen,
        formal_spec::{FormalRuleOption, formal_spec_screen},
        home::home_screen,
        project_detail::project_detail_screen,
        project_form::project_form_screen,
        rules::rules_screen,
        scenarios::scenario_review_screen,
        tasks::tasks_screen,
        tdd_plan::tdd_plan_screen,
        team::team_screen,
        validation_checklist::validation_checklist_screen,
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
    pub feature_description_content: text_editor::Content,
    pub feature_error: Option<String>,
    pub ai_feature_description_mode: bool,

    // feature edit (inline, in the list)
    pub editing_feature: Option<FeatureId>,
    pub feature_edit_code: String,
    pub feature_edit_title: String,
    pub feature_edit_description_content: text_editor::Content,
    pub feature_edit_error: Option<String>,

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
    pub ai_rule_suggestion: Option<RuleImprovementSuggestion>,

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

    // team
    pub team_members: Vec<TeamMember>,
    pub team_member_name: String,
    pub team_member_role: TeamRole,
    pub team_member_email: String,
    pub team_error: Option<String>,

    // analysis - NF requirements
    pub nf_requirements: Vec<NfRequirement>,
    pub nf_desc_draft: String,
    pub nf_category: NfCategory,
    pub nf_criteria_draft: String,
    pub nf_priority: TaskPriority,
    pub nf_error: Option<String>,

    // analysis - risks
    pub risk_items: Vec<RiskItem>,
    pub risk_desc_draft: String,
    pub risk_probability: RiskLevel,
    pub risk_impact: RiskLevel,
    pub risk_mitigation_draft: String,
    pub risk_error: Option<String>,

    // design
    pub pattern_preview: Option<String>,
    pub solid_preview: Option<String>,
    pub design_export_result: Option<String>,

    // backlog
    pub tasks: Vec<DomainTask>,
    pub backlog_stage_filter: StageFilter,
    pub backlog_status_filter: StatusFilter,
    pub backlog_json_export_result: Option<String>,

    // validation
    pub validation_export_result: Option<String>,

    // audit
    pub audit_preview: Option<String>,
    pub audit_export_result: Option<String>,

    // deployment
    pub deployment_export_result: Option<String>,

    // repositories (share a single connection)
    repository: SqliteProjectRepository,
    actor_repo: SqliteActorRepository,
    feature_repo: SqliteFeatureRepository,
    rule_repo: SqliteBusinessRuleRepository,
    schema_repo: SqliteFormalSchemaRepository,
    team_member_repo: SqliteTeamMemberRepository,
    task_repo: SqliteTaskRepository,
    nf_requirement_repo: SqliteNfRequirementRepository,
    risk_item_repo: SqliteRiskItemRepository,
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
        let team_member_repo = SqliteTeamMemberRepository::new(conn.clone());
        let task_repo = SqliteTaskRepository::new(conn.clone());
        let nf_requirement_repo = SqliteNfRequirementRepository::new(conn.clone());
        let risk_item_repo = SqliteRiskItemRepository::new(conn.clone());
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
            feature_description_content: text_editor::Content::new(),
            feature_error: None,
            ai_feature_description_mode: false,
            editing_feature: None,
            feature_edit_code: String::new(),
            feature_edit_title: String::new(),
            feature_edit_description_content: text_editor::Content::new(),
            feature_edit_error: None,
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
            ai_rule_suggestion: None,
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
            team_members: Vec::new(),
            team_member_name: String::new(),
            team_member_role: TeamRole::ProductOwner,
            team_member_email: String::new(),
            team_error: None,
            nf_requirements: Vec::new(),
            nf_desc_draft: String::new(),
            nf_category: NfCategory::Performance,
            nf_criteria_draft: String::new(),
            nf_priority: TaskPriority::Medium,
            nf_error: None,
            risk_items: Vec::new(),
            risk_desc_draft: String::new(),
            risk_probability: RiskLevel::Medium,
            risk_impact: RiskLevel::Medium,
            risk_mitigation_draft: String::new(),
            risk_error: None,
            pattern_preview: None,
            solid_preview: None,
            design_export_result: None,
            tasks: Vec::new(),
            backlog_stage_filter: StageFilter::All,
            backlog_status_filter: StatusFilter::All,
            backlog_json_export_result: None,
            validation_export_result: None,
            audit_preview: None,
            audit_export_result: None,
            deployment_export_result: None,
            repository,
            actor_repo,
            feature_repo,
            rule_repo,
            schema_repo,
            team_member_repo,
            task_repo,
            nf_requirement_repo,
            risk_item_repo,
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
            Message::FeatureDescriptionAction(action) => {
                self.feature_description_content.perform(action);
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
                    Ok(mut feature) => {
                        let desc = self.feature_description_content.text();
                        if !desc.trim().is_empty() {
                            feature.update_description(desc.trim(), now);
                        }
                        match self.feature_repo.create(&feature) {
                            Ok(()) => {
                                self.features = self
                                    .feature_repo
                                    .list_by_project(&project_id)
                                    .unwrap_or_default();
                                self.feature_code.clear();
                                self.feature_title.clear();
                                self.feature_description_content = text_editor::Content::new();
                                self.save_status = SaveStatus::Saved;
                            }
                            Err(e) => {
                                self.feature_error = Some(format!("Error al guardar: {e}"));
                            }
                        }
                    }
                    Err(e) => {
                        self.feature_error = Some(e.to_string());
                    }
                }
            }
            Message::DeleteFeature(feature_id, project_id) => {
                if let Err(e) = self.feature_repo.delete(&feature_id) {
                    error!("Error deleting feature: {e}");
                }
                if self.editing_feature.as_ref() == Some(&feature_id) {
                    self.cancel_feature_edit();
                }
                self.features = self
                    .feature_repo
                    .list_by_project(&project_id)
                    .unwrap_or_default();
            }
            Message::MoveFeatureUp(feature_id, project_id) => {
                self.move_feature(&feature_id, &project_id, MoveDirection::Up);
            }
            Message::MoveFeatureDown(feature_id, project_id) => {
                self.move_feature(&feature_id, &project_id, MoveDirection::Down);
            }
            Message::StartEditFeature(feature_id, project_id) => {
                if let Some(f) = self
                    .features
                    .iter()
                    .find(|f| f.id() == &feature_id)
                    .cloned()
                {
                    self.feature_edit_code = f.code().to_owned();
                    self.feature_edit_title = f.title().to_owned();
                    self.feature_edit_description_content = text_editor::Content::with_text(f.description());
                    self.feature_edit_error = None;
                    self.editing_feature = Some(feature_id);
                } else {
                    // Lazy load if the list is empty (we navigated straight here).
                    self.features = self
                        .feature_repo
                        .list_by_project(&project_id)
                        .unwrap_or_default();
                    if let Some(f) = self
                        .features
                        .iter()
                        .find(|f| f.id() == &feature_id)
                        .cloned()
                    {
                        self.feature_edit_code = f.code().to_owned();
                        self.feature_edit_title = f.title().to_owned();
                        self.feature_edit_description_content = text_editor::Content::with_text(f.description());
                        self.feature_edit_error = None;
                        self.editing_feature = Some(feature_id);
                    }
                }
            }
            Message::EditFeatureCodeChanged(s) => {
                self.feature_edit_code = s;
                self.feature_edit_error = None;
            }
            Message::EditFeatureTitleChanged(s) => {
                self.feature_edit_title = s;
                self.feature_edit_error = None;
            }
            Message::EditFeatureDescriptionAction(action) => {
                self.feature_edit_description_content.perform(action);
                self.feature_edit_error = None;
            }
            Message::SaveFeatureEdit(project_id) => {
                let Some(feature_id) = self.editing_feature.clone() else {
                    return Task::none();
                };
                let now = Utc::now();
                let Some(feature) = self
                    .features
                    .iter()
                    .find(|f| f.id() == &feature_id)
                    .cloned()
                else {
                    self.feature_edit_error = Some("Funcionalidad no encontrada.".to_owned());
                    return Task::none();
                };
                let mut updated = feature;
                if let Err(e) = updated.update_code(&self.feature_edit_code, now) {
                    self.feature_edit_error = Some(e.to_string());
                    return Task::none();
                }
                if let Err(e) = updated.update_title(&self.feature_edit_title, now) {
                    self.feature_edit_error = Some(e.to_string());
                    return Task::none();
                }
                let edit_desc = self.feature_edit_description_content.text();
                updated.update_description(edit_desc.trim(), now);
                match self.feature_repo.update(&updated) {
                    Ok(()) => {
                        self.features = self
                            .feature_repo
                            .list_by_project(&project_id)
                            .unwrap_or_default();
                        self.cancel_feature_edit();
                        self.save_status = SaveStatus::Saved;
                    }
                    Err(e) => {
                        // The most likely cause is the unique (project_id, code)
                        // constraint when the user types a duplicate code.
                        self.feature_edit_error = Some(format!("No se pudo guardar: {e}"));
                    }
                }
            }
            Message::CancelFeatureEdit => {
                self.cancel_feature_edit();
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
            Message::AiRuleImprovementReady(text) => {
                self.ai_loading = false;
                self.ai_rule_suggestion = Some(parse_rule_improvement(&text));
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
                self.ai_feature_description_mode = false;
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
            Message::AiSuggestFeatureTitle(_project_id) => {
                if self.ai_loading {
                    return Task::none();
                }
                let input = FeatureTitleSuggestionInput {
                    feature_code: self.feature_code.clone(),
                    current_title: self.feature_title.clone(),
                    project_name: self
                        .current_project
                        .as_ref()
                        .map(|p| p.name().to_owned())
                        .unwrap_or_default(),
                    project_objective: self
                        .current_project
                        .as_ref()
                        .map(|p| p.objective().to_owned())
                        .unwrap_or_default(),
                    existing_features: self
                        .features
                        .iter()
                        .map(|f| format!("{}: {}", f.code(), f.title()))
                        .collect(),
                };
                let assistant = self.ai_assistant.clone();
                self.ai_loading = true;
                self.ai_suggestion = None;
                self.ai_suggestion_label =
                    Some("Sugerencia de título para funcionalidad".to_owned());
                self.ai_error = None;
                return Task::future(async move {
                    match assistant.suggest_feature_title(input).await {
                        Ok(t) => Message::AiSuggestionReady(t),
                        Err(e) => Message::AiError(e),
                    }
                });
            }
            Message::AiApplyFeatureTitleSuggestion(text) => {
                let cleaned = text.trim().to_owned();
                if !cleaned.is_empty() {
                    self.feature_title = cleaned;
                }
                self.ai_suggestion = None;
                self.ai_suggestion_label = None;
                self.ai_feature_description_mode = false;
            }
            Message::AiSuggestFeatureDescription(_project_id) => {
                if self.ai_loading {
                    return Task::none();
                }
                let input = FeatureDescriptionSuggestionInput {
                    feature_code: self.feature_code.clone(),
                    feature_title: self.feature_title.clone(),
                    current_description: self.feature_description_content.text(),
                    project_name: self
                        .current_project
                        .as_ref()
                        .map(|p| p.name().to_owned())
                        .unwrap_or_default(),
                    project_objective: self
                        .current_project
                        .as_ref()
                        .map(|p| p.objective().to_owned())
                        .unwrap_or_default(),
                };
                let assistant = self.ai_assistant.clone();
                self.ai_loading = true;
                self.ai_suggestion = None;
                self.ai_suggestion_label =
                    Some("Sugerencia de descripción para funcionalidad".to_owned());
                self.ai_error = None;
                self.ai_feature_description_mode = true;
                return Task::future(async move {
                    match assistant.suggest_feature_description(input).await {
                        Ok(t) => Message::AiSuggestionReady(t),
                        Err(e) => Message::AiError(e),
                    }
                });
            }
            Message::AiApplyFeatureDescriptionSuggestion(text) => {
                let cleaned = text.trim().to_owned();
                if !cleaned.is_empty() {
                    self.feature_description_content = text_editor::Content::with_text(&cleaned);
                }
                self.ai_suggestion = None;
                self.ai_suggestion_label = None;
                self.ai_feature_description_mode = false;
            }
            Message::AiSuggestRuleImprovement(_project_id, _feature_id) => {
                if self.ai_loading {
                    return Task::none();
                }
                let current_feature = self.current_feature.clone();
                let (feature_code, feature_title) = current_feature
                    .as_ref()
                    .map(|f| (f.code().to_owned(), f.title().to_owned()))
                    .unwrap_or_default();
                let existing_rules: Vec<String> = self
                    .rules
                    .iter()
                    .map(|r| format!("{}: {}", r.code(), r.title()))
                    .collect();
                let input = RuleImprovementInput {
                    rule_code: self.rule_code.clone(),
                    current_title: self.rule_title.clone(),
                    current_description: self.rule_desc.clone(),
                    feature_code: feature_code.clone(),
                    feature_title: feature_title.clone(),
                    project_name: self
                        .current_project
                        .as_ref()
                        .map(|p| p.name().to_owned())
                        .unwrap_or_default(),
                    project_objective: self
                        .current_project
                        .as_ref()
                        .map(|p| p.objective().to_owned())
                        .unwrap_or_default(),
                    existing_rules,
                };
                let assistant = self.ai_assistant.clone();
                self.ai_loading = true;
                self.ai_rule_suggestion = None;
                self.ai_error = None;
                // Hint to the user which feature/rule this targets.
                self.ai_suggestion_label = Some(format!(
                    "Mejorar regla {} ({}): {}",
                    feature_code, feature_title, self.rule_code
                ));
                return Task::future(async move {
                    match assistant.suggest_rule_improvement(input).await {
                        Ok(t) => Message::AiRuleImprovementReady(t),
                        Err(e) => Message::AiError(e),
                    }
                });
            }
            Message::AiApplyRuleImprovement { title, description } => {
                if !title.trim().is_empty() {
                    self.rule_title = title;
                }
                if !description.trim().is_empty() {
                    self.rule_desc = description;
                }
                self.ai_rule_suggestion = None;
                self.ai_suggestion = None;
                self.ai_suggestion_label = None;
                self.ai_error = None;
            }

            // ── team ──────────────────────────────────────────────────────
            Message::GoToTeam(id) => {
                self.team_members = self
                    .team_member_repo
                    .list_by_project(&id)
                    .unwrap_or_default();
                self.team_member_name.clear();
                self.team_member_role = TeamRole::ProductOwner;
                self.team_member_email.clear();
                self.team_error = None;
                self.screen = Screen::Team(id);
            }
            Message::TeamMemberNameChanged(s) => {
                self.team_member_name = s;
                self.team_error = None;
            }
            Message::TeamMemberRoleChanged(r) => {
                self.team_member_role = r;
            }
            Message::TeamMemberEmailChanged(s) => {
                self.team_member_email = s;
            }
            Message::CreateTeamMember(project_id) => {
                let now = Utc::now();
                match TeamMember::new(
                    TeamMemberId::new(),
                    project_id.clone(),
                    &self.team_member_name,
                    self.team_member_role.clone(),
                    &self.team_member_email,
                    now,
                    now,
                ) {
                    Ok(member) => match self.team_member_repo.create(&member) {
                        Ok(()) => {
                            self.team_members = self
                                .team_member_repo
                                .list_by_project(&project_id)
                                .unwrap_or_default();
                            self.team_member_name.clear();
                            self.team_member_email.clear();
                            self.team_member_role = TeamRole::ProductOwner;
                            self.save_status = SaveStatus::Saved;
                        }
                        Err(e) => {
                            self.team_error = Some(format!("Error al guardar: {e}"));
                        }
                    },
                    Err(e) => {
                        self.team_error = Some(e.to_string());
                    }
                }
            }
            Message::DeleteTeamMember(member_id, project_id) => {
                if let Err(e) = self.team_member_repo.delete(&member_id) {
                    error!("Error deleting team member: {e}");
                }
                self.team_members = self
                    .team_member_repo
                    .list_by_project(&project_id)
                    .unwrap_or_default();
            }

            // ── analysis ──────────────────────────────────────────────────
            Message::GoToAnalysis(id) => {
                self.nf_requirements = self
                    .nf_requirement_repo
                    .list_by_project(&id)
                    .unwrap_or_default();
                self.risk_items = self.risk_item_repo.list_by_project(&id).unwrap_or_default();
                self.nf_desc_draft.clear();
                self.nf_criteria_draft.clear();
                self.nf_error = None;
                self.risk_desc_draft.clear();
                self.risk_mitigation_draft.clear();
                self.risk_error = None;
                self.screen = Screen::Analysis(id);
            }
            Message::NfDescChanged(s) => {
                self.nf_desc_draft = s;
                self.nf_error = None;
            }
            Message::NfCategoryChanged(c) => {
                self.nf_category = c;
            }
            Message::NfCriteriaChanged(s) => {
                self.nf_criteria_draft = s;
            }
            Message::NfPriorityChanged(p) => {
                self.nf_priority = p;
            }
            Message::CreateNfReq(project_id) => {
                let now = Utc::now();
                match NfRequirement::new(
                    NfRequirementId::new(),
                    project_id.clone(),
                    self.nf_category.clone(),
                    &self.nf_desc_draft,
                    &self.nf_criteria_draft,
                    self.nf_priority.clone(),
                    now,
                    now,
                ) {
                    Ok(req) => match self.nf_requirement_repo.create(&req) {
                        Ok(()) => {
                            self.nf_requirements = self
                                .nf_requirement_repo
                                .list_by_project(&project_id)
                                .unwrap_or_default();
                            self.nf_desc_draft.clear();
                            self.nf_criteria_draft.clear();
                            self.save_status = SaveStatus::Saved;
                        }
                        Err(e) => {
                            self.nf_error = Some(format!("Error al guardar: {e}"));
                        }
                    },
                    Err(e) => {
                        self.nf_error = Some(e.to_string());
                    }
                }
            }
            Message::DeleteNfReq(req_id, project_id) => {
                if let Err(e) = self.nf_requirement_repo.delete(&req_id) {
                    error!("Error deleting NF requirement: {e}");
                }
                self.nf_requirements = self
                    .nf_requirement_repo
                    .list_by_project(&project_id)
                    .unwrap_or_default();
            }
            Message::RiskDescChanged(s) => {
                self.risk_desc_draft = s;
                self.risk_error = None;
            }
            Message::RiskProbChanged(l) => {
                self.risk_probability = l;
            }
            Message::RiskImpactChanged(l) => {
                self.risk_impact = l;
            }
            Message::RiskMitigationChanged(s) => {
                self.risk_mitigation_draft = s;
            }
            Message::CreateRiskItem(project_id) => {
                use specforge_bdd::domain::enums::SdlcStage;
                let now = Utc::now();
                match RiskItem::new(
                    RiskItemId::new(),
                    project_id.clone(),
                    &self.risk_desc_draft,
                    self.risk_probability.clone(),
                    self.risk_impact.clone(),
                    &self.risk_mitigation_draft,
                    SdlcStage::Analysis,
                    now,
                    now,
                ) {
                    Ok(item) => match self.risk_item_repo.create(&item) {
                        Ok(()) => {
                            self.risk_items = self
                                .risk_item_repo
                                .list_by_project(&project_id)
                                .unwrap_or_default();
                            self.risk_desc_draft.clear();
                            self.risk_mitigation_draft.clear();
                            self.risk_probability = RiskLevel::Medium;
                            self.risk_impact = RiskLevel::Medium;
                            self.save_status = SaveStatus::Saved;
                        }
                        Err(e) => {
                            self.risk_error = Some(format!("Error al guardar: {e}"));
                        }
                    },
                    Err(e) => {
                        self.risk_error = Some(e.to_string());
                    }
                }
            }
            Message::DeleteRiskItem(item_id, project_id) => {
                if let Err(e) = self.risk_item_repo.delete(&item_id) {
                    error!("Error deleting risk item: {e}");
                }
                self.risk_items = self
                    .risk_item_repo
                    .list_by_project(&project_id)
                    .unwrap_or_default();
            }

            // ── design ────────────────────────────────────────────────────
            Message::GoToDesign(id) => {
                self.pattern_preview = None;
                self.solid_preview = None;
                self.design_export_result = None;
                self.screen = Screen::Design(id);
            }
            Message::AnalyzePatterns(project_id) => {
                let features = self
                    .feature_repo
                    .list_by_project(&project_id)
                    .unwrap_or_default();
                let actors = self
                    .actor_repo
                    .list_by_project(&project_id)
                    .unwrap_or_default();
                let mut all_rules: Vec<specforge_bdd::domain::business_rule::BusinessRule> =
                    Vec::new();
                for f in &features {
                    let rules = self.rule_repo.list_by_feature(f.id()).unwrap_or_default();
                    all_rules.extend(rules);
                }
                let suggestions =
                    design_pattern_suggester::suggest_patterns(&features, &all_rules, &actors);
                let name = self
                    .current_project
                    .as_ref()
                    .map(|p| p.name())
                    .unwrap_or("Proyecto");
                self.pattern_preview = Some(design_pattern_suggester::generate_report(
                    &suggestions,
                    name,
                ));
                let solid_input = SolidReviewInput {
                    project_name: name,
                    features: &features,
                    rules: &all_rules,
                    actors: &actors,
                };
                self.solid_preview =
                    Some(solid_review_generator::generate_solid_review(&solid_input));
            }
            Message::ExportDesignPatterns => {
                if let Some(preview) = &self.pattern_preview {
                    let name = self
                        .current_project
                        .as_ref()
                        .map(|p| normalize_filename(p.name()))
                        .unwrap_or_else(|| "proyecto".to_owned());
                    let path = resolve_export_path(&format!("{name}_PATRONES_DISEÑO.md"));
                    match std::fs::write(&path, preview) {
                        Ok(()) => {
                            self.design_export_result =
                                Some(format!("Exportado en {}", path.display()));
                        }
                        Err(e) => {
                            self.design_export_result = Some(format!("Error al exportar: {e}"));
                        }
                    }
                }
            }
            Message::ExportSolidReview => {
                if let Some(preview) = &self.solid_preview {
                    let name = self
                        .current_project
                        .as_ref()
                        .map(|p| normalize_filename(p.name()))
                        .unwrap_or_else(|| "proyecto".to_owned());
                    let path = resolve_export_path(&format!("{name}_REVISION_SOLID.md"));
                    match std::fs::write(&path, preview) {
                        Ok(()) => {
                            self.design_export_result =
                                Some(format!("Exportado en {}", path.display()));
                        }
                        Err(e) => {
                            self.design_export_result = Some(format!("Error al exportar: {e}"));
                        }
                    }
                }
            }

            // ── tasks / backlog ────────────────────────────────────────────
            Message::GoToTasks(id) => {
                self.tasks = self.task_repo.list_by_project(&id).unwrap_or_default();
                self.team_members = self
                    .team_member_repo
                    .list_by_project(&id)
                    .unwrap_or_default();
                self.backlog_stage_filter = StageFilter::All;
                self.backlog_status_filter = StatusFilter::All;
                self.backlog_json_export_result = None;
                self.screen = Screen::Tasks(id);
            }
            Message::SeedBacklog(project_id) => {
                let features = self
                    .feature_repo
                    .list_by_project(&project_id)
                    .unwrap_or_default();
                let actors = self
                    .actor_repo
                    .list_by_project(&project_id)
                    .unwrap_or_default();
                let mut all_rules: Vec<specforge_bdd::domain::business_rule::BusinessRule> =
                    Vec::new();
                for f in &features {
                    let rules = self.rule_repo.list_by_feature(f.id()).unwrap_or_default();
                    all_rules.extend(rules);
                }
                let n_features = features.len();
                let n_actors = actors.len();
                let n_rules = all_rules.len();
                let team = self
                    .team_member_repo
                    .list_by_project(&project_id)
                    .unwrap_or_default();
                let now = Utc::now();
                for st in seed_tasks(n_features, n_actors, n_rules) {
                    let assignee_id = team
                        .iter()
                        .find(|m| m.role().to_string() == st.role_name)
                        .map(|m| m.id().clone());
                    if let Ok(task) = DomainTask::new(
                        TaskId::new(),
                        project_id.clone(),
                        assignee_id,
                        st.stage,
                        st.priority,
                        st.title,
                        "",
                        TaskStatus::Pending,
                        now,
                        now,
                    ) {
                        let _ = self.task_repo.create(&task);
                    }
                }
                self.tasks = self
                    .task_repo
                    .list_by_project(&project_id)
                    .unwrap_or_default();
                self.team_members = team;
                self.save_status = SaveStatus::Saved;
            }
            Message::UpdateTaskStatus(task_id, status) => {
                if let Err(e) = self.task_repo.update_status(&task_id, &status) {
                    error!("Error updating task status: {e}");
                } else if let Some(t) = self
                    .tasks
                    .iter_mut()
                    .find(|t: &&mut DomainTask| t.id() == &task_id)
                {
                    t.set_status(status);
                }
            }
            Message::DeleteTask(task_id, _project_id) => {
                if let Err(e) = self.task_repo.delete(&task_id) {
                    error!("Error deleting task: {e}");
                } else {
                    self.tasks.retain(|t: &DomainTask| t.id() != &task_id);
                }
            }
            Message::BacklogStageFilterChanged(f) => {
                self.backlog_stage_filter = f;
            }
            Message::BacklogStatusFilterChanged(f) => {
                self.backlog_status_filter = f;
            }
            Message::ExportBacklogJson => {
                let team = &self.team_members;
                let mut json = String::from("[\n");
                let task_count = self.tasks.len();
                for (i, task) in self.tasks.iter().enumerate() {
                    let assignee_name = team
                        .iter()
                        .find(|m: &&TeamMember| {
                            task.assignee_id().map(|id| id == m.id()).unwrap_or(false)
                        })
                        .map(|m| m.name())
                        .unwrap_or("Sin asignar");
                    let comma = if i + 1 < task_count { "," } else { "" };
                    json.push_str(&format!(
                        "  {{\n    \"id\": \"{}\",\n    \"title\": \"{}\",\n    \"stage\": \"{}\",\n    \"priority\": \"{}\",\n    \"status\": \"{}\",\n    \"assignee\": \"{}\"\n  }}{}\n",
                        task.id(),
                        task.title().replace('"', "\\\""),
                        task.stage(),
                        task.priority(),
                        task.status(),
                        assignee_name,
                        comma,
                    ));
                }
                json.push(']');
                let name = self
                    .current_project
                    .as_ref()
                    .map(|p| normalize_filename(p.name()))
                    .unwrap_or_else(|| "proyecto".to_owned());
                let path = resolve_export_path(&format!("{name}_BACKLOG.json"));
                match std::fs::write(&path, &json) {
                    Ok(()) => {
                        self.backlog_json_export_result =
                            Some(format!("Exportado en {}", path.display()));
                    }
                    Err(e) => {
                        self.backlog_json_export_result = Some(format!("Error al exportar: {e}"));
                    }
                }
            }

            // ── validation ────────────────────────────────────────────────
            Message::GoToValidation(id) => {
                self.actors = self.actor_repo.list_by_project(&id).unwrap_or_default();
                self.features = self.feature_repo.list_by_project(&id).unwrap_or_default();
                let mut all_rules: Vec<specforge_bdd::domain::business_rule::BusinessRule> =
                    Vec::new();
                for f in &self.features.clone() {
                    let rules = self.rule_repo.list_by_feature(f.id()).unwrap_or_default();
                    all_rules.extend(rules);
                }
                self.rules = all_rules;
                self.nf_requirements = self
                    .nf_requirement_repo
                    .list_by_project(&id)
                    .unwrap_or_default();
                self.risk_items = self.risk_item_repo.list_by_project(&id).unwrap_or_default();
                self.validation_export_result = None;
                self.screen = Screen::Validation(id);
            }
            Message::ExportValidation => {
                let actors = &self.actors;
                let features = &self.features;
                let rules = &self.rules;
                let nf_reqs = &self.nf_requirements;
                let risk_items = &self.risk_items;
                let mut report = String::new();
                report.push_str("# Informe de Validación\n\n");
                report.push_str(&format!("- Actores: {}\n", actors.len()));
                report.push_str(&format!("- Funcionalidades: {}\n", features.len()));
                report.push_str(&format!("- Reglas: {}\n", rules.len()));
                report.push_str(&format!("- RNF: {}\n", nf_reqs.len()));
                report.push_str(&format!("- Riesgos: {}\n", risk_items.len()));
                let name = self
                    .current_project
                    .as_ref()
                    .map(|p| normalize_filename(p.name()))
                    .unwrap_or_else(|| "proyecto".to_owned());
                let path = resolve_export_path(&format!("{name}_VALIDACION.md"));
                match std::fs::write(&path, &report) {
                    Ok(()) => {
                        self.validation_export_result =
                            Some(format!("Exportado en {}", path.display()));
                    }
                    Err(e) => {
                        self.validation_export_result = Some(format!("Error al exportar: {e}"));
                    }
                }
            }

            // ── audit ─────────────────────────────────────────────────────
            Message::GoToAudit(id) => {
                self.audit_preview = None;
                self.audit_export_result = None;
                self.screen = Screen::Audit(id);
            }
            Message::GenerateSolidReview(project_id) => {
                let features = self
                    .feature_repo
                    .list_by_project(&project_id)
                    .unwrap_or_default();
                let actors = self
                    .actor_repo
                    .list_by_project(&project_id)
                    .unwrap_or_default();
                let mut all_rules: Vec<specforge_bdd::domain::business_rule::BusinessRule> =
                    Vec::new();
                for f in &features {
                    let rules = self.rule_repo.list_by_feature(f.id()).unwrap_or_default();
                    all_rules.extend(rules);
                }
                let name = self
                    .current_project
                    .as_ref()
                    .map(|p| p.name())
                    .unwrap_or("Proyecto");
                let input = SolidReviewInput {
                    project_name: name,
                    features: &features,
                    rules: &all_rules,
                    actors: &actors,
                };
                self.audit_preview = Some(solid_review_generator::generate_solid_review(&input));
            }

            // ── deployment ────────────────────────────────────────────────
            Message::GoToDeployment(id) => {
                self.deployment_export_result = None;
                self.screen = Screen::Deployment(id);
            }
            Message::ExportFullPackage => {
                let name = self
                    .current_project
                    .as_ref()
                    .map(|p| normalize_filename(p.name()))
                    .unwrap_or_else(|| "proyecto".to_owned());
                let mut exported: Vec<String> = Vec::new();
                let mut errors: Vec<String> = Vec::new();

                if let Some(pid) = screen_project_id(&self.screen).cloned() {
                    // Feature file
                    let feature_content = self.build_gherkin_preview(&pid);
                    let path = resolve_export_path(&format!("{name}.feature"));
                    match std::fs::write(&path, &feature_content) {
                        Ok(()) => exported.push(path.display().to_string()),
                        Err(e) => errors.push(format!("{e}")),
                    }
                    // TDD plan
                    let tdd_content = self.build_tdd_preview(&pid);
                    let path = resolve_export_path(&format!("{name}_PLAN_TDD.md"));
                    match std::fs::write(&path, &tdd_content) {
                        Ok(()) => exported.push(path.display().to_string()),
                        Err(e) => errors.push(format!("{e}")),
                    }
                }

                if !exported.is_empty() {
                    self.deployment_export_result =
                        Some(format!("Exportados: {} archivo(s)", exported.len()));
                } else if !errors.is_empty() {
                    self.deployment_export_result =
                        Some(format!("Error al exportar: {}", errors.join(", ")));
                }
            }
        }
        Task::none()
    }

    fn cancel_feature_edit(&mut self) {
        self.editing_feature = None;
        self.feature_edit_code.clear();
        self.feature_edit_title.clear();
        self.feature_edit_description_content = text_editor::Content::new();
        self.feature_edit_error = None;
    }

    fn move_feature(
        &mut self,
        feature_id: &FeatureId,
        project_id: &ProjectId,
        direction: MoveDirection,
    ) {
        if self.features.len() < 2 {
            return;
        }
        let Some(pos) = self.features.iter().position(|f| f.id() == feature_id) else {
            return;
        };
        let target = match direction {
            MoveDirection::Up => pos.saturating_sub(1),
            MoveDirection::Down => pos + 1,
        };
        if target == pos || target >= self.features.len() {
            return;
        }
        self.features.swap(pos, target);
        let ordered_ids: Vec<FeatureId> = self.features.iter().map(|f| f.id().clone()).collect();
        if let Err(e) = self.feature_repo.reorder(project_id, &ordered_ids) {
            error!("Error reordering features: {e}");
            // Roll back the local view to match the (unchanged) DB.
            self.features = self
                .feature_repo
                .list_by_project(project_id)
                .unwrap_or_default();
        }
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
                &self.feature_description_content,
                self.feature_error.as_deref(),
                crate::ui::screens::features::FeatureEditDraft {
                    editing: self.editing_feature.as_ref(),
                    code: &self.feature_edit_code,
                    title: &self.feature_edit_title,
                    description_content: &self.feature_edit_description_content,
                    error: self.feature_edit_error.as_deref(),
                },
                crate::ui::screens::features::FeatureAiState {
                    loading: self.ai_loading,
                    configured: self.ai_assistant.is_configured(),
                    suggestion: self.ai_suggestion.as_deref(),
                    suggestion_label: self.ai_suggestion_label.as_deref(),
                    error: self.ai_error.as_deref(),
                    for_description: self.ai_feature_description_mode,
                },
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
                crate::ui::screens::rules::RuleAiState {
                    loading: self.ai_loading,
                    configured: self.ai_assistant.is_configured(),
                    suggestion: self.ai_rule_suggestion.as_ref(),
                    error: self.ai_error.as_deref(),
                },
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
            Screen::Team(project_id) => team_screen(
                project_id,
                &self.team_members,
                &self.team_member_name,
                &self.team_member_role,
                &self.team_member_email,
                self.team_error.as_deref(),
            ),
            Screen::Analysis(project_id) => analysis_screen(
                project_id,
                &self.nf_requirements,
                &self.nf_desc_draft,
                &self.nf_category,
                &self.nf_criteria_draft,
                &self.nf_priority,
                self.nf_error.as_deref(),
                &self.risk_items,
                &self.risk_desc_draft,
                &self.risk_probability,
                &self.risk_impact,
                &self.risk_mitigation_draft,
                self.risk_error.as_deref(),
            ),
            Screen::Design(project_id) => design_patterns_screen(
                project_id,
                self.pattern_preview.as_deref(),
                self.solid_preview.as_deref(),
                self.design_export_result.as_deref(),
            ),
            Screen::Tasks(project_id) => tasks_screen(
                project_id,
                &self.tasks,
                &self.team_members,
                &self.backlog_stage_filter,
                &self.backlog_status_filter,
                self.backlog_json_export_result.as_deref(),
            ),
            Screen::Validation(project_id) => validation_checklist_screen(
                project_id,
                &self.actors,
                &self.features,
                &self.rules,
                &self.nf_requirements,
                &self.risk_items,
                self.feature_preview.is_some(),
                self.tdd_preview.is_some(),
                self.validation_export_result.as_deref(),
            ),
            Screen::Audit(project_id) => audit_screen(
                project_id,
                self.audit_preview.as_deref(),
                self.audit_export_result.as_deref(),
            ),
            Screen::Deployment(project_id) => {
                deployment_screen(project_id, self.deployment_export_result.as_deref())
            }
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
        | Screen::FormalSpec(id)
        | Screen::Team(id)
        | Screen::Analysis(id)
        | Screen::Design(id)
        | Screen::Tasks(id)
        | Screen::Validation(id)
        | Screen::Audit(id)
        | Screen::Deployment(id) => Some(id),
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

#[derive(Debug, Clone, PartialEq)]
pub struct RuleImprovementSuggestion {
    pub title: String,
    pub description: String,
}

enum MoveDirection {
    Up,
    Down,
}

/// Parses the raw text returned by the AI for `suggest_rule_improvement`.
///
/// The prompt asks the model to respond with two labelled lines:
///
///     TÍTULO: <title>
///     DESCRIPCIÓN: <description>
///
/// This function splits the response on those labels, tolerates extra
/// whitespace, and falls back to keeping the entire text in the description
/// if the model didn't follow the format (or returned an empty title).
pub fn parse_rule_improvement(text: &str) -> RuleImprovementSuggestion {
    let mut title = String::new();
    let mut description = String::new();
    let mut in_description = false;
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            if in_description && !description.is_empty() {
                description.push('\n');
            }
            continue;
        }
        if let Some(rest) = strip_label(trimmed, "TÍTULO") {
            if !in_description {
                title = rest.trim().to_owned();
            }
        } else if let Some(rest) = strip_label(trimmed, "DESCRIPCIÓN") {
            in_description = true;
            description = rest.trim().to_owned();
        } else if in_description {
            if !description.is_empty() {
                // Preserve line breaks in multi-line descriptions while
                // still joining accidental single-line continuations with
                // a space.
                let last_char = description.chars().last();
                let needs_separator = !matches!(last_char, Some('\n') | Some(' ') | None);
                if needs_separator {
                    description.push('\n');
                }
            }
            description.push_str(trimmed);
        }
    }
    if title.is_empty() {
        return RuleImprovementSuggestion {
            title: String::new(),
            description: text.trim().to_owned(),
        };
    }
    RuleImprovementSuggestion { title, description }
}

fn strip_label<'a>(line: &'a str, label: &str) -> Option<&'a str> {
    // Case-insensitive prefix match on the label followed by ":" or "：".
    // We must slice on char boundaries (not byte offsets) because the label
    // may contain multi-byte chars (e.g. the Í in TÍTULO).
    let line = line.trim_start();
    let prefix_chars: Vec<char> = label.chars().collect();
    let prefix_byte_len: usize = prefix_chars.iter().map(|c| c.len_utf8()).sum();
    if line.len() < prefix_byte_len {
        return None;
    }
    let line_prefix = &line[..prefix_byte_len];
    let label_lower = label.to_lowercase();
    let line_prefix_lower = line_prefix.to_lowercase();
    if line_prefix_lower != label_lower {
        return None;
    }
    let after = line[prefix_byte_len..].trim_start();
    if let Some(rest) = after.strip_prefix(':') {
        return Some(rest.trim_start());
    }
    if let Some(rest) = after.strip_prefix('：') {
        return Some(rest.trim_start());
    }
    None
}

#[cfg(test)]
mod rule_improvement_parser_tests {
    use super::parse_rule_improvement;

    #[test]
    fn parses_well_formed_response() {
        let raw = "TÍTULO: El correo del técnico debe ser único en el sistema\n\nDESCRIPCIÓN: El sistema rechaza cualquier intento de registrar o actualizar un técnico con un correo que ya exista para otro técnico activo.";
        let parsed = parse_rule_improvement(raw);
        assert_eq!(
            parsed.title,
            "El correo del técnico debe ser único en el sistema"
        );
        assert!(parsed.description.starts_with("El sistema rechaza"));
    }

    #[test]
    fn handles_extra_whitespace_and_blank_lines() {
        let raw = "   TÍTULO:   Título limpio  \n\n\n  DESCRIPCIÓN:   Texto con espacios sobrantes.\nSegunda línea de la descripción.";
        let parsed = parse_rule_improvement(raw);
        assert_eq!(parsed.title, "Título limpio");
        assert_eq!(
            parsed.description,
            "Texto con espacios sobrantes.\nSegunda línea de la descripción."
        );
    }

    #[test]
    fn falls_back_to_full_text_when_format_missing() {
        let raw = "El correo debe ser único, no se permiten duplicados";
        let parsed = parse_rule_improvement(raw);
        assert_eq!(parsed.title, "");
        assert_eq!(parsed.description, raw);
    }

    #[test]
    fn description_only_with_title_label() {
        let raw = "TÍTULO: Título sugerido";
        let parsed = parse_rule_improvement(raw);
        assert_eq!(parsed.title, "Título sugerido");
        assert_eq!(parsed.description, "");
    }

    #[test]
    fn accepts_fullwidth_colon() {
        let raw = "TÍTULO：Título\n\nDESCRIPCIÓN：Detalle";
        let parsed = parse_rule_improvement(raw);
        assert_eq!(parsed.title, "Título");
        assert_eq!(parsed.description, "Detalle");
    }
}
