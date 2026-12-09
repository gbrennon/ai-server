package test

import com.googlecode.lanterna.input.{KeyType, KeyStroke}

import adapters.inmemory.InMemoryTaskRepository
import adapters.ui.{KeyAction, KeyMapping}
import application.ListTasksService
import domain.TaskItem

class HexagonalSpec extends munit.FunSuite:

  test("in-memory adapter returns its seeded data through the repository port") {
    val repo = new InMemoryTaskRepository(List(TaskItem(7, "alpha"), TaskItem(8, "beta")))
    assertEquals(repo.findAll(), List(TaskItem(7, "alpha"), TaskItem(8, "beta")))
  }

  test("seeded adapter exposes three sample tasks") {
    assertEquals(InMemoryTaskRepository.seeded().findAll().size, 3)
  }

  test("use case lists tasks sorted by id regardless of storage order") {
    val repo = new InMemoryTaskRepository(List(TaskItem(3, "c"), TaskItem(1, "a"), TaskItem(2, "b")))
    val ids = ListTasksService(repo).listTasks().map(_.id)
    assertEquals(ids, List(1, 2, 3))
  }

  test("'q' quits the UI loop") {
    assertEquals(KeyMapping.actionFor(new KeyStroke(java.lang.Character.valueOf('q'), false, false)), KeyAction.Quit)
  }

  test("Esc quits the UI loop") {
    assertEquals(KeyMapping.actionFor(new KeyStroke(KeyType.Escape)), KeyAction.Quit)
  }

  test("any other key continues the UI loop") {
    assertEquals(KeyMapping.actionFor(new KeyStroke(java.lang.Character.valueOf('x'), false, false)), KeyAction.Continue)
    assertEquals(KeyMapping.actionFor(new KeyStroke(KeyType.ArrowUp)), KeyAction.Continue)
    assertEquals(KeyMapping.actionFor(new KeyStroke(KeyType.Enter)), KeyAction.Continue)
  }
