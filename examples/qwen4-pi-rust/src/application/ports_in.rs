use crate::domain::{RepoError, Task, TaskRepository}; 

/// Inbound port: the use-case interface exposed to adapters (CLI/UI). 
pub trait TaskService: Send + Sync { 
    fn list_tasks(&self) -> Vec<Task>; 
    fn add_task(&self, title: impl Into<String>) -> Result<Task, ServiceError>; 
    fn toggle_task(&self, id: &uuid::Uuid) -> Result<(), ServiceError>; 
} 

#[derive(Debug, thiserror::Error)] pub enum ServiceError { #[error("task title must not be empty")] EmptyTitle, #[error("repository error: {0}")] Repository(String), } 

impl From<RepoError> for ServiceError { fn from(e: RepoError) -> Self { Self::Repository(format!("{e}")) } } 

/// Concrete service wiring domain logic with an outbound repository. 
pub struct DefaultTaskService<R: TaskRepository> { repo: R } 

impl<R: TaskRepository> DefaultTaskService<R> { pub fn new(repo: R) -> Self { Self { repo } } } 

impl<R: TaskRepository + 'static> TaskService for DefaultTaskService<R> { 
    fn list_tasks(&self) -> Vec<Task> { self.repo.list_all().unwrap_or_default() } 
    
    fn add_task(&self, title: impl Into<String>) -> Result<Task, ServiceError> { 
        let t = title.into(); if t.trim().is_empty() { return Err(ServiceError::EmptyTitle); } Ok(self.repo.save(Task::new(t))?) 
    } 
    
    fn toggle_task(&self, id: &uuid::Uuid) -> Result<(), ServiceError> { 
        match self.repo.find_by_id(*id)? { Some(mut task) => { task.toggle_completion(); self.repo.save(task)?; Ok(()) }, None => Err(ServiceError::Repository(format!("id={id}"))) } 
    } 
} 

#[cfg(test)] mod tests {} 

