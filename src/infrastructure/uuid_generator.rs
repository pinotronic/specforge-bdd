use uuid::Uuid;

use crate::ports::id_generator::IdGenerator;

pub struct UuidGenerator;

impl IdGenerator for UuidGenerator {
    fn new_id(&self) -> String {
        Uuid::new_v4().to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uuid_generator_produces_unique_ids() {
        let generator = UuidGenerator;
        let id1 = generator.new_id();
        let id2 = generator.new_id();
        assert_ne!(id1, id2);
        assert_eq!(id1.len(), 36);
    }
}
