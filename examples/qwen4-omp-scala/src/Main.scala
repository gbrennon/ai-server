package app

import adapters.inmemory.InMemoryTaskRepository
import adapters.ui.TerminalUi
import application.ListTasksService

/** Composition root: wires domain ports to their adapters and starts the driving adapter. */
object Main:
  def main(args: Array[String]): Unit =
    val repository = InMemoryTaskRepository.seeded()          // outbound adapter -> outbound port
    val useCase = ListTasksService(repository)                // inbound service -> outbound port
    TerminalUi(useCase).run()                                 // driving adapter -> inbound port
