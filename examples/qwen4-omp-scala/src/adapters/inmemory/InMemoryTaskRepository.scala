package adapters.inmemory

import domain.{TaskItem, TaskRepository}

/** Outbound adapter: read-only in-memory implementation of [[domain.TaskRepository]]. */
final class InMemoryTaskRepository(initial: List[TaskItem]) extends TaskRepository:
  private val tasks: List[TaskItem] = initial

  override def findAll(): List[TaskItem] = tasks

object InMemoryTaskRepository:
  /** Adapter wired with sample data for the terminal UI. */
  def seeded(): InMemoryTaskRepository =
    new InMemoryTaskRepository(
      List(
        TaskItem(3, "Review pull requests"),
        TaskItem(1, "Write release notes"),
        TaskItem(2, "Fix flaky integration test")
      )
    )
