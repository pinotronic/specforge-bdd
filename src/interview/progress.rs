#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SectionStatus {
    Complete,
    Current,
    Pending,
}

#[derive(Debug, Clone)]
pub struct SectionInfo {
    pub name: String,
    pub status: SectionStatus,
}

#[derive(Debug, Clone)]
pub struct InterviewProgress {
    pub sections: Vec<SectionInfo>,
    pub overall_percent: u8,
    pub next_action: String,
}
