use uuid::Uuid; use crate::domain::task::Task; 

/// Outbound port (repository contract). Implementations live outside the domain. 
pub trait TaskRepository: Send + Sync { fn save(&self, task: Task) -> Result<Task, RepoError>; 
fn find_by_id(&self, id: Uuid) -> Result<Option<Task>, RepoError>; fn list_all(&self) -> Result<Vec<Task>, RepoError>; } 

#[derive(Debug, thiserror::Error)] pub enum RepoError { #[error("storage failure")] Storage(String), #[error("not found")] NotFound(Uuid) } 

// Convert repo errors into service-level strings so we can map them in application layer. 
impl From<RepoError> for String { fn from(e: RepoError) -> Self { format!("{e}") } } 

