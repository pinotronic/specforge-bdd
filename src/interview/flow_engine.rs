use crate::interview::progress::{InterviewProgress, SectionInfo, SectionStatus};

#[derive(Debug, Clone, Default)]
pub struct ProjectFlowState {
    pub has_name: bool,
    pub has_objective: bool,
    pub actor_count: usize,
    pub feature_count: usize,
    pub rule_count: usize,
    pub scenario_count: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FlowStep {
    FillProjectInfo,
    AddActors,
    AddFeatures,
    AddRules,
    GenerateScenarios,
    Complete,
}

pub struct FlowEngine;

impl FlowEngine {
    pub fn current_step(state: &ProjectFlowState) -> FlowStep {
        if !state.has_name || !state.has_objective {
            return FlowStep::FillProjectInfo;
        }
        if state.actor_count == 0 {
            return FlowStep::AddActors;
        }
        if state.feature_count == 0 {
            return FlowStep::AddFeatures;
        }
        if state.rule_count == 0 {
            return FlowStep::AddRules;
        }
        if state.scenario_count == 0 {
            return FlowStep::GenerateScenarios;
        }
        FlowStep::Complete
    }

    pub fn progress(state: &ProjectFlowState) -> InterviewProgress {
        let step = Self::current_step(state);

        let sections = vec![
            Self::make_section(
                "Información",
                state.has_name && state.has_objective,
                &step,
                &FlowStep::FillProjectInfo,
            ),
            Self::make_section(
                "Actores",
                state.actor_count > 0,
                &step,
                &FlowStep::AddActors,
            ),
            Self::make_section(
                "Funcionalidades",
                state.feature_count > 0,
                &step,
                &FlowStep::AddFeatures,
            ),
            Self::make_section("Reglas", state.rule_count > 0, &step, &FlowStep::AddRules),
            Self::make_section(
                "Escenarios",
                state.scenario_count > 0,
                &step,
                &FlowStep::GenerateScenarios,
            ),
        ];

        let completed = sections
            .iter()
            .filter(|s| s.status == SectionStatus::Complete)
            .count();
        let percent = ((completed * 100) / sections.len()) as u8;
        let next_action = Self::next_action_label(&step);

        InterviewProgress {
            sections,
            overall_percent: percent,
            next_action,
        }
    }

    pub fn next_action_label(step: &FlowStep) -> String {
        match step {
            FlowStep::FillProjectInfo => "Completa el nombre y objetivo del proyecto".to_owned(),
            FlowStep::AddActors => "Registra al menos un actor del sistema".to_owned(),
            FlowStep::AddFeatures => "Define las funcionalidades del sistema".to_owned(),
            FlowStep::AddRules => "Agrega reglas de negocio a cada funcionalidad".to_owned(),
            FlowStep::GenerateScenarios => "Genera los escenarios Gherkin y exporta".to_owned(),
            FlowStep::Complete => "Proyecto completo. Puedes exportar la documentación.".to_owned(),
        }
    }

    fn make_section(
        name: &str,
        is_complete: bool,
        current_step: &FlowStep,
        section_step: &FlowStep,
    ) -> SectionInfo {
        let status = if is_complete {
            SectionStatus::Complete
        } else if current_step == section_step {
            SectionStatus::Current
        } else {
            SectionStatus::Pending
        };
        SectionInfo {
            name: name.to_owned(),
            status,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn empty() -> ProjectFlowState {
        ProjectFlowState::default()
    }

    #[test]
    fn empty_project_starts_at_fill_info() {
        assert_eq!(
            FlowEngine::current_step(&empty()),
            FlowStep::FillProjectInfo
        );
    }

    #[test]
    fn only_name_still_requires_objective() {
        let state = ProjectFlowState {
            has_name: true,
            ..empty()
        };
        assert_eq!(FlowEngine::current_step(&state), FlowStep::FillProjectInfo);
    }

    #[test]
    fn info_complete_moves_to_add_actors() {
        let state = ProjectFlowState {
            has_name: true,
            has_objective: true,
            ..empty()
        };
        assert_eq!(FlowEngine::current_step(&state), FlowStep::AddActors);
    }

    #[test]
    fn with_actors_moves_to_add_features() {
        let state = ProjectFlowState {
            has_name: true,
            has_objective: true,
            actor_count: 1,
            ..empty()
        };
        assert_eq!(FlowEngine::current_step(&state), FlowStep::AddFeatures);
    }

    #[test]
    fn with_features_moves_to_add_rules() {
        let state = ProjectFlowState {
            has_name: true,
            has_objective: true,
            actor_count: 1,
            feature_count: 1,
            ..empty()
        };
        assert_eq!(FlowEngine::current_step(&state), FlowStep::AddRules);
    }

    #[test]
    fn with_rules_moves_to_generate_scenarios() {
        let state = ProjectFlowState {
            has_name: true,
            has_objective: true,
            actor_count: 1,
            feature_count: 1,
            rule_count: 1,
            scenario_count: 0,
        };
        assert_eq!(
            FlowEngine::current_step(&state),
            FlowStep::GenerateScenarios
        );
    }

    #[test]
    fn with_scenarios_step_is_complete() {
        let state = ProjectFlowState {
            has_name: true,
            has_objective: true,
            actor_count: 1,
            feature_count: 1,
            rule_count: 1,
            scenario_count: 1,
        };
        assert_eq!(FlowEngine::current_step(&state), FlowStep::Complete);
    }

    #[test]
    fn progress_percent_zero_for_empty() {
        assert_eq!(FlowEngine::progress(&empty()).overall_percent, 0);
    }

    #[test]
    fn progress_80_when_all_except_scenarios() {
        let state = ProjectFlowState {
            has_name: true,
            has_objective: true,
            actor_count: 1,
            feature_count: 1,
            rule_count: 1,
            scenario_count: 0,
        };
        assert_eq!(FlowEngine::progress(&state).overall_percent, 80);
    }

    #[test]
    fn progress_100_when_complete() {
        let state = ProjectFlowState {
            has_name: true,
            has_objective: true,
            actor_count: 1,
            feature_count: 1,
            rule_count: 1,
            scenario_count: 1,
        };
        assert_eq!(FlowEngine::progress(&state).overall_percent, 100);
    }

    #[test]
    fn next_action_label_is_non_empty_for_all_steps() {
        for step in [
            FlowStep::FillProjectInfo,
            FlowStep::AddActors,
            FlowStep::AddFeatures,
            FlowStep::AddRules,
            FlowStep::GenerateScenarios,
            FlowStep::Complete,
        ] {
            assert!(!FlowEngine::next_action_label(&step).is_empty());
        }
    }
}
