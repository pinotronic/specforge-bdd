use crate::domain::errors::ValidationError;

pub struct GherkinParserAdapter;

impl GherkinParserAdapter {
    pub fn validate(feature_text: &str) -> Result<(), ValidationError> {
        gherkin::Feature::parse(feature_text, gherkin::GherkinEnv::default())
            .map(|_| ())
            .map_err(|e| ValidationError::InvalidGherkinSyntax(e.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn minimal_valid_feature() -> &'static str {
        "# language: es\n\nCaracterística: Agenda médica\n\n  Escenario: Caso de prueba\n    Dado que existe un horario libre\n    Cuando se reserva el horario\n    Entonces la cita queda registrada\n"
    }

    #[test]
    fn valid_feature_passes_validation() {
        let result = GherkinParserAdapter::validate(minimal_valid_feature());
        assert!(result.is_ok(), "Expected Ok but got: {result:?}");
    }

    #[test]
    fn invalid_feature_returns_error() {
        let invalid_text = "esto no es gherkin válido\n;;;;\n";
        let result = GherkinParserAdapter::validate(invalid_text);
        assert!(result.is_err());
        if let Err(ValidationError::InvalidGherkinSyntax(_)) = result {
        } else {
            panic!("Expected InvalidGherkinSyntax");
        }
    }

    #[test]
    fn spanish_feature_without_language_header_fails() {
        // The gherkin parser requires # language: es to recognize Spanish keywords.
        // Without the header, "Característica", "Dado", etc. are unknown.
        let text = "Característica: Prueba\n\n  Escenario: S1\n    Dado algo\n    Cuando pasa\n    Entonces ocurre\n";
        let result = GherkinParserAdapter::validate(text);
        assert!(
            result.is_err(),
            "Spanish keywords without language header should fail"
        );
    }

    #[test]
    fn english_feature_without_language_header_passes() {
        let text = "Feature: Demo\n\n  Scenario: S1\n    Given something\n    When something happens\n    Then it works\n";
        let result = GherkinParserAdapter::validate(text);
        assert!(result.is_ok(), "Expected Ok but got: {result:?}");
    }
}
