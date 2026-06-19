use crate::domain::{actor::Actor, business_rule::BusinessRule, feature::Feature};

pub struct PatternSuggestion {
    pub name: &'static str,
    pub category: &'static str,
    pub intent: &'static str,
    pub when_to_use: &'static str,
    pub solid_principles: &'static [&'static str],
    pub triggers: &'static [&'static str],
}

static PATTERNS: &[PatternSuggestion] = &[
    PatternSuggestion {
        name: "Repository",
        category: "Arquitectural",
        intent: "Abstrae el acceso a datos detrás de una interfaz de colección",
        when_to_use: "Cuando necesitas desacoplar la lógica de negocio del mecanismo de persistencia",
        solid_principles: &["D - Inversión de dependencias", "O - Abierto/Cerrado"],
        triggers: &[
            "repositorio",
            "almacen",
            "base de datos",
            "persistencia",
            "guardar",
        ],
    },
    PatternSuggestion {
        name: "Factory Method",
        category: "Creacional",
        intent: "Define una interfaz para crear objetos dejando que las subclases decidan la clase a instanciar",
        when_to_use: "Cuando el tipo exacto del objeto a crear no se conoce hasta el tiempo de ejecución",
        solid_principles: &["O - Abierto/Cerrado", "D - Inversión de dependencias"],
        triggers: &["crear", "instanciar", "tipo", "variante"],
    },
    PatternSuggestion {
        name: "Strategy",
        category: "Comportamiento",
        intent: "Define una familia de algoritmos encapsulados e intercambiables",
        when_to_use: "Cuando necesitas variar el comportamiento de un objeto en tiempo de ejecución",
        solid_principles: &["O - Abierto/Cerrado", "D - Inversión de dependencias"],
        triggers: &["algoritmo", "calculo", "regla", "política", "variante"],
    },
    PatternSuggestion {
        name: "Observer",
        category: "Comportamiento",
        intent: "Define una dependencia uno-a-muchos para notificar cambios de estado",
        when_to_use: "Cuando un cambio en un objeto requiere notificar a otros objetos desconocidos",
        solid_principles: &["O - Abierto/Cerrado", "D - Inversión de dependencias"],
        triggers: &["notificar", "evento", "cambio", "suscribir", "alerta"],
    },
    PatternSuggestion {
        name: "Decorator",
        category: "Estructural",
        intent: "Añade responsabilidades a un objeto dinámicamente",
        when_to_use: "Cuando necesitas añadir funcionalidad a objetos individuales sin afectar a otros",
        solid_principles: &["O - Abierto/Cerrado", "S - Responsabilidad única"],
        triggers: &["añadir", "extender", "comportamiento", "opcional", "plugin"],
    },
    PatternSuggestion {
        name: "Facade",
        category: "Estructural",
        intent: "Provee una interfaz simplificada a un subsistema complejo",
        when_to_use: "Cuando quieres proporcionar una interfaz simple a un subsistema complejo",
        solid_principles: &["S - Responsabilidad única", "D - Inversión de dependencias"],
        triggers: &["simplificar", "interfaz", "integración", "subsistema"],
    },
    PatternSuggestion {
        name: "Command",
        category: "Comportamiento",
        intent: "Encapsula una solicitud como un objeto",
        when_to_use: "Cuando necesitas parametrizar operaciones, soportar historial o colas de comandos",
        solid_principles: &["O - Abierto/Cerrado", "S - Responsabilidad única"],
        triggers: &["accion", "historial", "deshacer", "cola", "solicitud"],
    },
    PatternSuggestion {
        name: "State",
        category: "Comportamiento",
        intent: "Permite a un objeto alterar su comportamiento cuando cambia su estado interno",
        when_to_use: "Cuando el comportamiento de un objeto depende de su estado y debe cambiar en tiempo de ejecución",
        solid_principles: &["O - Abierto/Cerrado", "S - Responsabilidad única"],
        triggers: &["estado", "transicion", "ciclo", "flujo", "paso"],
    },
    PatternSuggestion {
        name: "Adapter",
        category: "Estructural",
        intent: "Convierte la interfaz de una clase en otra interfaz que el cliente espera",
        when_to_use: "Cuando necesitas usar una clase existente pero su interfaz no coincide con lo que necesitas",
        solid_principles: &["O - Abierto/Cerrado", "D - Inversión de dependencias"],
        triggers: &[
            "convertir",
            "compatibilidad",
            "externo",
            "legacy",
            "integrar",
        ],
    },
    PatternSuggestion {
        name: "Singleton",
        category: "Creacional",
        intent: "Asegura que una clase tenga solo una instancia y proporciona un punto de acceso global",
        when_to_use: "Cuando exactamente un objeto necesita coordinar acciones en todo el sistema",
        solid_principles: &["S - Responsabilidad única"],
        triggers: &["unico", "global", "configuracion", "conexion"],
    },
    PatternSuggestion {
        name: "Template Method",
        category: "Comportamiento",
        intent: "Define el esqueleto de un algoritmo en una clase base, dejando algunos pasos a las subclases",
        when_to_use: "Cuando tienes múltiples clases que implementan algoritmos similares con pequeñas variaciones",
        solid_principles: &["O - Abierto/Cerrado", "D - Inversión de dependencias"],
        triggers: &["proceso", "pasos", "flujo", "secuencia", "algoritmo"],
    },
    PatternSuggestion {
        name: "Builder",
        category: "Creacional",
        intent: "Separa la construcción de un objeto complejo de su representación",
        when_to_use: "Cuando la creación de un objeto requiere muchos pasos o configuraciones",
        solid_principles: &["S - Responsabilidad única", "O - Abierto/Cerrado"],
        triggers: &[
            "construir",
            "complejo",
            "paso a paso",
            "configurar",
            "parametros",
        ],
    },
    PatternSuggestion {
        name: "Proxy",
        category: "Estructural",
        intent: "Proporciona un sustituto o marcador de posición para otro objeto",
        when_to_use: "Cuando necesitas controlar el acceso a un objeto, añadir caché o logging",
        solid_principles: &["O - Abierto/Cerrado", "D - Inversión de dependencias"],
        triggers: &["cache", "control", "acceso", "permisos", "validar"],
    },
    PatternSuggestion {
        name: "Chain of Responsibility",
        category: "Comportamiento",
        intent: "Pasa solicitudes a lo largo de una cadena de manejadores",
        when_to_use: "Cuando más de un objeto puede manejar una solicitud y el manejador no se conoce a priori",
        solid_principles: &["O - Abierto/Cerrado", "S - Responsabilidad única"],
        triggers: &["validacion", "filtro", "cadena", "procesamiento", "regla"],
    },
    PatternSuggestion {
        name: "CQRS",
        category: "Arquitectural",
        intent: "Separa las operaciones de lectura (Query) de las de escritura (Command)",
        when_to_use: "Cuando los modelos de lectura y escritura tienen diferentes requisitos de escalabilidad",
        solid_principles: &["S - Responsabilidad única", "I - Segregación de interfaces"],
        triggers: &[
            "consulta",
            "comando",
            "lectura",
            "escritura",
            "separar",
            "reporte",
        ],
    },
];

pub fn suggest_patterns(
    features: &[Feature],
    rules: &[BusinessRule],
    actors: &[Actor],
) -> Vec<&'static PatternSuggestion> {
    let mut combined = String::new();
    for f in features {
        combined.push_str(&f.title().to_lowercase());
        combined.push(' ');
        combined.push_str(&f.code().to_lowercase());
        combined.push(' ');
    }
    for r in rules {
        combined.push_str(&r.title().to_lowercase());
        combined.push(' ');
        combined.push_str(&r.description().to_lowercase());
        combined.push(' ');
    }
    for a in actors {
        combined.push_str(&a.name().to_lowercase());
        combined.push(' ');
    }

    let mut suggestions: Vec<&'static PatternSuggestion> = PATTERNS
        .iter()
        .filter(|p| p.triggers.iter().any(|t| combined.contains(t)))
        .collect();

    suggestions.truncate(8);
    suggestions
}

pub fn generate_report(suggestions: &[&PatternSuggestion], project_name: &str) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "# Patrones de diseño sugeridos — {project_name}\n\n"
    ));

    if suggestions.is_empty() {
        out.push_str(
            "No se encontraron coincidencias de patrones basadas en el contenido del proyecto.\n\n",
        );
        out.push_str(
            "Considera revisar los títulos de funcionalidades y reglas para activar sugerencias.\n",
        );
        return out;
    }

    out.push_str(&format!(
        "Se encontraron **{}** patron(es) relevantes para este proyecto:\n\n",
        suggestions.len()
    ));

    for (i, p) in suggestions.iter().enumerate() {
        out.push_str(&format!("## {}. {} ({})\n\n", i + 1, p.name, p.category));
        out.push_str(&format!("**Intención:** {}\n\n", p.intent));
        out.push_str(&format!("**Cuándo usarlo:** {}\n\n", p.when_to_use));
        out.push_str("**Principios SOLID que apoya:**\n");
        for principle in p.solid_principles {
            out.push_str(&format!("- {principle}\n"));
        }
        out.push('\n');
    }

    out.push_str("---\n\n");
    out.push_str("*Sugerencias generadas por SpecForge BDD a partir del análisis de funcionalidades y reglas del proyecto.*\n");
    out
}
