use crate::domain::{actor::Actor, business_rule::BusinessRule, feature::Feature};

pub struct SolidReviewInput<'a> {
    pub project_name: &'a str,
    pub features: &'a [Feature],
    pub rules: &'a [BusinessRule],
    pub actors: &'a [Actor],
}

pub fn generate_solid_review(input: &SolidReviewInput) -> String {
    let mut out = String::new();
    out.push_str(&format!("# Revisión SOLID — {}\n\n", input.project_name));
    out.push_str("Este documento presenta un checklist de revisión basado en los 5 principios SOLID aplicados al proyecto actual.\n\n");

    let n_features = input.features.len();
    let n_rules = input.rules.len();
    let n_actors = input.actors.len();

    // S - Single Responsibility
    out.push_str("## S — Principio de Responsabilidad Única (SRP)\n\n");
    out.push_str("*Cada clase/módulo debe tener una sola razón para cambiar.*\n\n");
    out.push_str("### Checklist\n");
    out.push_str("- [ ] Cada funcionalidad tiene una responsabilidad bien definida y delimitada\n");
    out.push_str("- [ ] Las reglas de negocio están separadas de la lógica de presentación\n");
    out.push_str("- [ ] Los actores del sistema interactúan con módulos especializados\n");
    out.push_str(
        "- [ ] No hay funcionalidades que mezclen múltiples responsabilidades en una sola\n",
    );

    out.push_str("\n### Observaciones del proyecto\n");
    if n_features > 0 {
        // Find features with many rules
        let heavy_features: Vec<&Feature> = input
            .features
            .iter()
            .filter(|_f| {
                // We count rules by feature - simplified check using total ratio
                n_rules > 0 && n_features > 0 && (n_rules / n_features) > 5
            })
            .collect();

        if !heavy_features.is_empty() {
            out.push_str(&format!(
                "- **Advertencia:** Se detectaron funcionalidades con alta densidad de reglas (promedio {:.1} regla(s) por funcionalidad). Considera dividir funcionalidades complejas.\n",
                n_rules as f32 / n_features as f32
            ));
        } else {
            out.push_str(&format!(
                "- El proyecto tiene {n_features} funcionalidad(es) con un promedio de {:.1} regla(s) cada una. La distribución parece adecuada.\n",
                if n_features > 0 { n_rules as f32 / n_features as f32 } else { 0.0 }
            ));
        }
    } else {
        out.push_str("- No hay funcionalidades registradas aún. Define funcionalidades con responsabilidades claras.\n");
    }
    out.push('\n');

    // O - Open/Closed
    out.push_str("## O — Principio Abierto/Cerrado (OCP)\n\n");
    out.push_str(
        "*Los módulos deben estar abiertos para extensión pero cerrados para modificación.*\n\n",
    );
    out.push_str("### Checklist\n");
    out.push_str(
        "- [ ] Las nuevas funcionalidades se pueden añadir sin modificar las existentes\n",
    );
    out.push_str("- [ ] Los algoritmos de negocio están abstraídos detrás de interfaces\n");
    out.push_str("- [ ] Las reglas de negocio pueden variar sin cambiar el núcleo del sistema\n");
    out.push_str("- [ ] Se usan patrones como Strategy o Template Method donde aplica\n");

    out.push_str("\n### Observaciones del proyecto\n");
    out.push_str(&format!(
        "- El proyecto tiene {n_features} funcionalidad(es). Verifica que añadir nuevas funcionalidades no requiera modificar las existentes.\n"
    ));
    out.push('\n');

    // L - Liskov Substitution
    out.push_str("## L — Principio de Sustitución de Liskov (LSP)\n\n");
    out.push_str("*Los objetos de una clase derivada deben poder sustituir a los de la clase base sin alterar el programa.*\n\n");
    out.push_str("### Checklist\n");
    out.push_str(
        "- [ ] Las implementaciones concretas respetan el contrato definido en las interfaces\n",
    );
    out.push_str("- [ ] Los repositorios implementan completamente los puertos definidos\n");
    out.push_str(
        "- [ ] No hay precondiciones más fuertes en las subclases que en las superclases\n",
    );
    out.push_str("- [ ] Las variantes de actores comparten comportamientos base coherentes\n");

    out.push_str("\n### Observaciones del proyecto\n");
    out.push_str(&format!(
        "- Se tienen {n_actors} tipo(s) de actor(es). Asegúrate que las implementaciones de cada tipo cumplen el contrato base del sistema.\n"
    ));
    out.push('\n');

    // I - Interface Segregation
    out.push_str("## I — Principio de Segregación de Interfaces (ISP)\n\n");
    out.push_str("*Los clientes no deben depender de interfaces que no usan.*\n\n");
    out.push_str("### Checklist\n");
    out.push_str("- [ ] Los repositorios tienen interfaces específicas por entidad\n");
    out.push_str("- [ ] Los actores solo acceden a las operaciones que les corresponden\n");
    out.push_str("- [ ] No hay interfaces \"gordas\" que mezclen múltiples responsabilidades\n");
    out.push_str("- [ ] Cada puerto del sistema tiene una responsabilidad clara y acotada\n");

    out.push_str("\n### Observaciones del proyecto\n");
    if n_actors > 3 {
        out.push_str(&format!(
            "- Con {n_actors} actor(es), verifica que cada uno tiene acceso solo a las operaciones que necesita (segregación de acceso).\n"
        ));
    } else {
        out.push_str("- El número de actores parece manejable. Define interfaces segregadas por rol de actor.\n");
    }
    out.push('\n');

    // D - Dependency Inversion
    out.push_str("## D — Principio de Inversión de Dependencias (DIP)\n\n");
    out.push_str("*Los módulos de alto nivel no deben depender de módulos de bajo nivel; ambos deben depender de abstracciones.*\n\n");
    out.push_str("### Checklist\n");
    out.push_str(
        "- [ ] La lógica de negocio depende de interfaces (puertos), no de implementaciones\n",
    );
    out.push_str("- [ ] Las implementaciones de infraestructura son inyectadas, no instanciadas directamente\n");
    out.push_str("- [ ] Los generadores de documentos dependen de abstracciones del dominio\n");
    out.push_str("- [ ] Las reglas de negocio no conocen detalles de persistencia o UI\n");

    out.push_str("\n### Observaciones del proyecto\n");
    out.push_str(&format!(
        "- El proyecto usa arquitectura hexagonal con puertos y adaptadores. Verifica que las {n_rules} regla(s) de negocio no tengan dependencias directas a infraestructura.\n"
    ));
    out.push('\n');

    out.push_str("---\n\n");
    out.push_str("*Revisión SOLID generada por SpecForge BDD. Completa el checklist después de revisar el código fuente.*\n");
    out
}
