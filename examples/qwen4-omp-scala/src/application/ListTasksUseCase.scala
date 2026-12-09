package application

import domain.{TaskItem, TaskRepository}

/** Inbound port: what driving adapters (UI, CLI) may ask of the application. */
trait ListTasksUseCase:
  def listTasks(): List[TaskItem]

/** Application service implementing the inbound port on top of the outbound repository port. */
final class ListTasksService(repository: TaskRepository) extends ListTasksUseCase:
  override def listTasks(): List[TaskItem] =
    repository.findAll().sortBy(_.id)
