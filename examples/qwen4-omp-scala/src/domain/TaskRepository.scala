package domain

/** Outbound port: persistence boundary owned by the domain/application side. */
trait TaskRepository:
  def findAll(): List[TaskItem]
