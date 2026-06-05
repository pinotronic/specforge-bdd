/// Converts an arbitrary string into a safe snake_case filename segment.
pub fn normalize_filename(name: &str) -> String {
    let normalized: String = name
        .chars()
        .map(|c| match c {
            'a'..='z' | '0'..='9' => c,
            'A'..='Z' => c.to_ascii_lowercase(),
            ' ' | '-' | '_' | '.' => '_',
            'á' | 'à' | 'ä' | 'â' | 'Á' | 'À' | 'Ä' | 'Â' => 'a',
            'é' | 'è' | 'ë' | 'ê' | 'É' | 'È' | 'Ë' | 'Ê' => 'e',
            'í' | 'ì' | 'ï' | 'î' | 'Í' | 'Ì' | 'Ï' | 'Î' => 'i',
            'ó' | 'ò' | 'ö' | 'ô' | 'Ó' | 'Ò' | 'Ö' | 'Ô' => 'o',
            'ú' | 'ù' | 'ü' | 'û' | 'Ú' | 'Ù' | 'Ü' | 'Û' => 'u',
            'ñ' | 'Ñ' => 'n',
            _ => '_',
        })
        .collect();

    normalized
        .split('_')
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("_")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lowercase_ascii_passes_through() {
        assert_eq!(normalize_filename("registro"), "registro");
    }

    #[test]
    fn uppercase_becomes_lowercase() {
        assert_eq!(normalize_filename("Agenda"), "agenda");
    }

    #[test]
    fn spaces_become_underscores() {
        assert_eq!(
            normalize_filename("registro de tecnicos"),
            "registro_de_tecnicos"
        );
    }

    #[test]
    fn accents_are_removed() {
        assert_eq!(normalize_filename("técnicos"), "tecnicos");
        assert_eq!(normalize_filename("médica"), "medica");
    }

    #[test]
    fn multiple_separators_collapse() {
        assert_eq!(normalize_filename("a  -  b"), "a_b");
    }

    #[test]
    fn full_feature_name_normalizes_correctly() {
        assert_eq!(
            normalize_filename("Registro de técnicos"),
            "registro_de_tecnicos"
        );
    }
}
