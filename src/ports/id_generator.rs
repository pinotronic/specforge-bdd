pub trait IdGenerator: Send + Sync {
    fn new_id(&self) -> String;
}
