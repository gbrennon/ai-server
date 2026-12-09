use std::{collections::HashMap, sync::{Arc, Mutex}}; use crate::domain::{RepoError, Task, TaskRepository}; 

#[derive(Clone)] pub struct InMemoryTaskRepo { tasks: Arc<Mutex<HashMap<uuid::Uuid, Task>>> } 
impl Default for InMemoryTaskRepo { fn default() -> Self { Self { tasks: Arc::new(Mutex::new(HashMap::new())) } } } 

impl TaskRepository for InMemoryTaskRepo { 
fn save(&self, t: Task) -> Result<Task, RepoError> { let id = t.id(); self.tasks.lock().unwrap().insert(id, t.clone()); Ok(t) } 
fn find_by_id(&self, id: uuid::Uuid) -> Result<Option<Task>, RepoError> { Ok(self.tasks.lock().unwrap().get(&id).cloned()) } 
fn list_all(&self) -> Result<Vec<Task>, RepoError> { let map = self.tasks.lock().unwrap(); Ok(map.values().cloned().collect()) } } 

#[cfg(test)] mod tests {} 

