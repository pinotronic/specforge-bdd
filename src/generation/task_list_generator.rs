use crate::domain::{
    actor::Actor,
    business_rule::BusinessRule,
    enums::{SdlcStage, TaskPriority},
    feature::Feature,
    team_member::TeamMember,
};

pub struct SeedTask {
    pub stage: SdlcStage,
    pub role_name: String,
    pub priority: TaskPriority,
    pub title: String,
}

fn priority_from_str(s: &str) -> TaskPriority {
    match s {
        "CRÍTICA" => TaskPriority::Critical,
        "ALTA" => TaskPriority::High,
        "BAJA" => TaskPriority::Low,
        _ => TaskPriority::Medium,
    }
}

pub fn seed_tasks(n_features: usize, n_actors: usize, n_rules: usize) -> Vec<SeedTask> {
    let stage_data = [
        (
            SdlcStage::Requirements,
            requirements_tasks(n_features, n_actors, &[]),
        ),
        (
            SdlcStage::Analysis,
            analysis_tasks(n_features, n_actors, &[]),
        ),
        (SdlcStage::Design, design_tasks(n_features, &[])),
        (
            SdlcStage::Specification,
            specification_tasks(n_features, n_rules, &[]),
        ),
        (SdlcStage::TestCreation, test_creation_tasks(n_rules, &[])),
        (SdlcStage::Coding, coding_tasks(n_features, &[])),
        (
            SdlcStage::Validation,
            validation_tasks(n_features, n_rules, &[]),
        ),
        (SdlcStage::Audit, audit_tasks(&[])),
        (SdlcStage::Implementation, implementation_tasks(&[])),
    ];

    let mut out = Vec::new();
    for (stage, role_tasks) in stage_data {
        for (role_name, items) in role_tasks {
            for (priority_str, title) in items {
                out.push(SeedTask {
                    stage: stage.clone(),
                    role_name: role_name.clone(),
                    priority: priority_from_str(&priority_str),
                    title,
                });
            }
        }
    }
    out
}

pub struct TaskListInput<'a> {
    pub project_name: &'a str,
    pub features: &'a [Feature],
    pub rules: &'a [BusinessRule],
    pub actors: &'a [Actor],
    pub team_members: &'a [TeamMember],
}

pub struct TaskListGenerator;

impl TaskListGenerator {
    pub fn generate(input: &TaskListInput<'_>) -> String {
        let mut out = String::new();
        out.push_str(&format!("# Lista de tareas — {}\n\n", input.project_name));

        let n_features = input.features.len();
        let n_actors = input.actors.len();
        let n_rules = input.rules.len();

        let stages = [
            SdlcStage::Requirements,
            SdlcStage::Analysis,
            SdlcStage::Design,
            SdlcStage::Specification,
            SdlcStage::TestCreation,
            SdlcStage::Coding,
            SdlcStage::Validation,
            SdlcStage::Audit,
            SdlcStage::Implementation,
        ];

        for stage in &stages {
            out.push_str(&format!("## Etapa: {}\n\n", stage));
            let tasks = stage_tasks(stage, n_features, n_actors, n_rules, input.team_members);
            for (role, items) in tasks {
                out.push_str(&format!("### {role}\n"));
                for (priority, task) in items {
                    out.push_str(&format!("- [ ] [{priority}] {task}\n"));
                }
                out.push('\n');
            }
        }
        out
    }
}

type StageTaskList = Vec<(String, Vec<(String, String)>)>;

fn stage_tasks(
    stage: &SdlcStage,
    n_features: usize,
    n_actors: usize,
    n_rules: usize,
    members: &[TeamMember],
) -> StageTaskList {
    match stage {
        SdlcStage::Requirements => requirements_tasks(n_features, n_actors, members),
        SdlcStage::Analysis => analysis_tasks(n_features, n_actors, members),
        SdlcStage::Design => design_tasks(n_features, members),
        SdlcStage::Specification => specification_tasks(n_features, n_rules, members),
        SdlcStage::TestCreation => test_creation_tasks(n_rules, members),
        SdlcStage::Coding => coding_tasks(n_features, members),
        SdlcStage::Validation => validation_tasks(n_features, n_rules, members),
        SdlcStage::Audit => audit_tasks(members),
        SdlcStage::Implementation => implementation_tasks(members),
    }
}

fn build_role_tasks(role: &str, items: Vec<(&str, &str)>) -> (String, Vec<(String, String)>) {
    (
        role.to_owned(),
        items
            .into_iter()
            .map(|(p, t)| (p.to_owned(), t.to_owned()))
            .collect(),
    )
}

fn requirements_tasks(
    n_features: usize,
    n_actors: usize,
    _members: &[TeamMember],
) -> StageTaskList {
    vec![
        build_role_tasks(
            "Product Owner",
            vec![
                (
                    "CRÍTICA",
                    &format!(
                        "Validar que los actores capturados representan a todos los usuarios reales ({n_actors} actor(es) registrado(s))"
                    ),
                ),
                (
                    "ALTA",
                    &format!("Revisar y priorizar las {n_features} funcionalidad(es) del backlog"),
                ),
                (
                    "ALTA",
                    "Definir criterios de aceptación para cada funcionalidad",
                ),
                ("MEDIA", "Documentar restricciones de negocio"),
            ],
        ),
        build_role_tasks(
            "Analista de Negocio",
            vec![
                (
                    "ALTA",
                    &format!(
                        "Verificar coherencia entre los {n_actors} actor(es) y las {n_features} funcionalidad(es)"
                    ),
                ),
                (
                    "ALTA",
                    "Entrevistar a los stakeholders para completar requisitos",
                ),
                ("MEDIA", "Crear glosario de términos del dominio"),
            ],
        ),
    ]
}

fn analysis_tasks(n_features: usize, n_actors: usize, _members: &[TeamMember]) -> StageTaskList {
    vec![
        build_role_tasks(
            "Analista de Negocio",
            vec![
                (
                    "ALTA",
                    &format!(
                        "Analizar impacto de las {n_features} funcionalidad(es) en los procesos existentes"
                    ),
                ),
                (
                    "ALTA",
                    "Identificar requisitos no funcionales de rendimiento y seguridad",
                ),
                ("MEDIA", "Documentar flujos de usuario para cada actor"),
            ],
        ),
        build_role_tasks(
            "Arquitecto",
            vec![
                (
                    "ALTA",
                    &format!(
                        "Evaluar complejidad técnica de {n_features} funcionalidad(es) con {n_actors} actor(es)"
                    ),
                ),
                ("ALTA", "Identificar riesgos técnicos y de integración"),
                ("MEDIA", "Definir restricciones de arquitectura"),
            ],
        ),
    ]
}

fn design_tasks(n_features: usize, _members: &[TeamMember]) -> StageTaskList {
    vec![
        build_role_tasks(
            "Arquitecto",
            vec![
                (
                    "CRÍTICA",
                    &format!(
                        "Diseñar arquitectura del sistema para {n_features} funcionalidad(es)"
                    ),
                ),
                ("ALTA", "Definir patrones de diseño a aplicar"),
                ("ALTA", "Crear diagrama de componentes"),
                ("MEDIA", "Revisar principios SOLID en el diseño propuesto"),
            ],
        ),
        build_role_tasks(
            "Tech Lead",
            vec![
                ("ALTA", "Validar decisiones de diseño con el equipo"),
                ("ALTA", "Definir convenciones de código"),
                ("MEDIA", "Planificar sprints de desarrollo"),
            ],
        ),
    ]
}

fn specification_tasks(
    n_features: usize,
    n_rules: usize,
    _members: &[TeamMember],
) -> StageTaskList {
    vec![
        build_role_tasks(
            "Analista de Negocio",
            vec![
                (
                    "CRÍTICA",
                    &format!("Documentar especificaciones BDD para {n_features} funcionalidad(es)"),
                ),
                (
                    "ALTA",
                    &format!("Revisar y validar {n_rules} regla(s) de negocio"),
                ),
                ("ALTA", "Crear escenarios Gherkin para casos principales"),
            ],
        ),
        build_role_tasks(
            "Tester",
            vec![
                (
                    "ALTA",
                    &format!("Revisar cobertura de escenarios BDD en {n_rules} regla(s)"),
                ),
                ("MEDIA", "Identificar casos de prueba faltantes"),
            ],
        ),
    ]
}

fn test_creation_tasks(n_rules: usize, _members: &[TeamMember]) -> StageTaskList {
    vec![
        build_role_tasks(
            "Tester",
            vec![
                (
                    "CRÍTICA",
                    &format!("Crear plan de pruebas TDD para {n_rules} regla(s) de negocio"),
                ),
                ("ALTA", "Escribir pruebas unitarias para cada regla"),
                ("ALTA", "Definir pruebas de integración"),
                ("MEDIA", "Configurar entorno de pruebas automatizadas"),
            ],
        ),
        build_role_tasks(
            "Desarrollador Backend",
            vec![
                ("ALTA", "Revisar pruebas unitarias y añadir casos límite"),
                ("MEDIA", "Configurar framework de pruebas en el proyecto"),
            ],
        ),
    ]
}

fn coding_tasks(n_features: usize, _members: &[TeamMember]) -> StageTaskList {
    vec![
        build_role_tasks(
            "Desarrollador Backend",
            vec![
                (
                    "CRÍTICA",
                    &format!("Implementar lógica de negocio para {n_features} funcionalidad(es)"),
                ),
                ("ALTA", "Implementar capa de repositorios y persistencia"),
                ("ALTA", "Ejecutar y pasar todas las pruebas unitarias"),
            ],
        ),
        build_role_tasks(
            "Desarrollador Frontend",
            vec![
                (
                    "ALTA",
                    &format!("Implementar UI para {n_features} funcionalidad(es)"),
                ),
                ("ALTA", "Integrar con APIs del backend"),
                ("MEDIA", "Asegurar accesibilidad y usabilidad"),
            ],
        ),
        build_role_tasks(
            "DevOps",
            vec![
                ("ALTA", "Configurar pipeline de CI/CD"),
                ("MEDIA", "Preparar entorno de staging"),
            ],
        ),
    ]
}

fn validation_tasks(n_features: usize, n_rules: usize, _members: &[TeamMember]) -> StageTaskList {
    vec![
        build_role_tasks(
            "Tester",
            vec![
                (
                    "CRÍTICA",
                    &format!("Ejecutar pruebas de aceptación para {n_features} funcionalidad(es)"),
                ),
                (
                    "ALTA",
                    &format!("Verificar cobertura de {n_rules} regla(s) de negocio"),
                ),
                ("ALTA", "Ejecutar pruebas de regresión completas"),
                ("MEDIA", "Documentar resultados de validación"),
            ],
        ),
        build_role_tasks(
            "Product Owner",
            vec![
                (
                    "CRÍTICA",
                    "Validar que todas las funcionalidades cumplen criterios de aceptación",
                ),
                ("ALTA", "Aprobar o rechazar funcionalidades implementadas"),
            ],
        ),
    ]
}

fn audit_tasks(_members: &[TeamMember]) -> StageTaskList {
    vec![
        build_role_tasks(
            "Auditor de Seguridad",
            vec![
                (
                    "CRÍTICA",
                    "Revisar cumplimiento de principios SOLID en el código",
                ),
                (
                    "CRÍTICA",
                    "Auditar seguridad: autenticación, autorización, inputs",
                ),
                ("ALTA", "Verificar manejo de errores y logging"),
                ("ALTA", "Revisar dependencias y vulnerabilidades conocidas"),
            ],
        ),
        build_role_tasks(
            "Arquitecto",
            vec![
                (
                    "ALTA",
                    "Validar que la implementación sigue la arquitectura diseñada",
                ),
                ("MEDIA", "Revisar deuda técnica acumulada"),
            ],
        ),
    ]
}

fn implementation_tasks(_members: &[TeamMember]) -> StageTaskList {
    vec![
        build_role_tasks(
            "DevOps",
            vec![
                ("CRÍTICA", "Configurar y validar entorno de producción"),
                ("CRÍTICA", "Ejecutar despliegue en producción"),
                ("ALTA", "Configurar monitoreo y alertas"),
                ("ALTA", "Documentar procedimiento de rollback"),
            ],
        ),
        build_role_tasks(
            "Tech Lead",
            vec![
                ("ALTA", "Coordinar despliegue con todos los equipos"),
                (
                    "ALTA",
                    "Verificar disponibilidad del sistema post-despliegue",
                ),
                ("MEDIA", "Crear informe de release"),
            ],
        ),
    ]
}
