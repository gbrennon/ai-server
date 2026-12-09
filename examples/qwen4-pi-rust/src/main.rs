#![allow(dead_code)]

mod adapters;
mod application;
mod domain;
mod ui;

use std::error::Error;

use crate::{adapters::in_memory::InMemoryTaskRepo, application::{DefaultTaskService, TaskService}, ui::run};

fn main() -> Result<(), Box<dyn Error>> { let repo = InMemoryTaskRepo::default(); 
let svc = DefaultTaskService::new(repo.clone()); // seed some data so list isn't empty at start 
svc.add_task("Read README")?; svc.add_task("Write code")?; svc.add_task("Run tests")?; 
run(&svc)?; Ok(()) }

